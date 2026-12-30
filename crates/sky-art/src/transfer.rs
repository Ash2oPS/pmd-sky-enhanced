//! The only transfer worker. The staging file also works for Android providers
//! that return a one-shot pipe rather than a regular seekable file.
use crate::{
    Shared,
    network::{self, Address, Response},
    package::{CHUNK, Error, HEADER, MAGIC, Manifest, Result},
    store::{self, Installed},
};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};

pub enum Source {
    Selected(File),
    Zip(File),
    Online(Address),
    Resume(Address),
}

pub fn run(work: &Shared, source: Source) -> Result<Option<Installed>> {
    let dir = &work.dir;
    let _guard = store::writer(dir, "transfer.lock")?;
    if let Source::Zip(file) = source {
        return crate::archive::install(work, file);
    }
    let result = run_locked(work, source);
    if !matches!(result, Err(Error::Stopped)) {
        let _ = fs::remove_file(dir.join("pending"));
        let _ = fs::remove_file(dir.join("incoming.part"));
    }
    result
}

fn read_exact(r: &mut impl Read, bytes: &mut [u8]) -> Result<()> {
    r.read_exact(bytes).map_err(|_| Error::Invalid)
}

fn run_locked(work: &Shared, source: Source) -> Result<Option<Installed>> {
    work.check()?;
    let dir = &work.dir;
    let path = dir.join("incoming.part");
    let resume = matches!(source, Source::Resume(_));
    let mut buffer = vec![0; CHUNK];
    let mut temp = if resume {
        if !path.symlink_metadata()?.is_file() {
            return Err(Error::Invalid);
        }
        OpenOptions::new().read(true).write(true).open(&path)?
    } else {
        for p in [dir.join("pending"), path.clone()] {
            if p.try_exists()? {
                if !p.symlink_metadata()?.is_file() {
                    return Err(Error::Storage);
                }
                fs::remove_file(p)?;
            }
        }
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .read(true)
            .open(&path)?
    };
    let mut address = None;
    let mut manifest = None;
    match source {
        Source::Zip(_) => return Err(Error::Invalid),
        Source::Selected(mut file) => {
            let mut first = [0; HEADER];
            read_exact(&mut file, &mut first[..8])?;
            if first.starts_with(MAGIC) {
                read_exact(&mut file, &mut first[8..])?;
                let header = Manifest::parse(first)?;
                temp.write_all(&first)?;
                receive(work, &mut temp, &mut file, &header, &mut buffer, false)?;
                manifest = Some(header);
            } else {
                let mut url = first[..8].to_vec();
                file.take(2049).read_to_end(&mut url)?;
                address = Some(Address::parse(&url)?);
            }
        }
        Source::Online(url) => address = Some(url),
        Source::Resume(url) => {
            let mut b = [0; HEADER];
            read_exact(&mut temp, &mut b)?;
            manifest = Some(Manifest::parse(b)?);
            temp.seek(SeekFrom::End(0))?;
            address = Some(url);
        }
    }
    if let Some(url) = &address {
        let agent = network::client();
        #[cfg(test)]
        let agent = work.agent.clone().unwrap_or(agent);
        loop {
            work.check()?;
            let result = remote(work, &agent, url, &mut temp, &mut manifest, &mut buffer);
            match result {
                Err(Error::Offline) => {
                    temp.sync_data()?;
                    work.interrupt()?;
                }
                Ok(true) => return Ok(None),
                Ok(false) => break,
                Err(e) => return Err(e),
            }
        }
    }
    work.verify()?;
    let header = manifest.ok_or(Error::Invalid)?;
    if temp.metadata()?.len() != header.total() {
        return Err(Error::Invalid);
    }
    temp.seek(SeekFrom::Start(HEADER as u64))?;
    let pack = store::publish(dir, &header, &mut temp, &work.forms, address, &|| {
        work.check()
    })?;
    Ok(Some(pack))
}

/// Return true for a generation already present and validated. A server that
/// ignores Range can restart at byte zero. A changed header may never be mixed
/// with a partial transfer from a different revision.
fn remote(
    work: &Shared,
    agent: &ureq::Agent,
    address: &Address,
    temp: &mut File,
    manifest: &mut Option<Manifest>,
    buffer: &mut [u8],
) -> Result<bool> {
    let offset = temp.stream_position()?;
    if let Some(m) = manifest {
        if offset > m.total() {
            return Err(Error::Invalid);
        }
        if offset == m.total() {
            return Ok(false);
        }
    }
    let Response {
        mut body,
        offset: actual,
        length,
    } = network::request(
        agent,
        address,
        offset,
        manifest.as_ref().map(Manifest::total),
    )?;
    if actual == 0 {
        let mut bytes = [0; HEADER];
        body.read_exact(&mut bytes).map_err(|_| Error::Offline)?;
        let header = Manifest::parse(bytes)?;
        if manifest.as_ref().is_some_and(|m| m.0 != bytes)
            || length.is_some_and(|n| n != header.total())
        {
            return Err(Error::Invalid);
        }
        let id = header.id();
        let current = work
            .lock()
            .installed
            .as_ref()
            .filter(|p| p.id.starts_with(&id))
            .map(|p| p.id.clone());
        if let Some(current) = current {
            work.verify()?;
            store::record(&work.dir, &current, Some(address))?;
            if let Some(pack) = work.lock().installed.as_mut() {
                pack.address = Some(address.clone())
            }
            return Ok(true);
        }
        if offset == 0 {
            temp.write_all(&bytes)?;
            temp.sync_data()?;
            store::atomic(&work.dir, "pending", address.as_str().as_bytes())?;
        } else {
            // The first complete version or resumed prefix wins. Checkpoints
            // also cover the discard loop on servers without Range support.
            let mut skip = offset - HEADER as u64;
            while skip != 0 {
                work.check()?;
                let len = buffer.len().min(skip as usize);
                body.read_exact(&mut buffer[..len])
                    .map_err(|_| Error::Offline)?;
                skip -= len as u64;
            }
        }
        *manifest = Some(header);
    }
    let header = manifest.as_ref().ok_or(Error::Invalid)?;
    receive(work, temp, &mut body, header, buffer, true)?;
    Ok(false)
}

fn receive(
    work: &Shared,
    temp: &mut File,
    reader: &mut impl Read,
    header: &Manifest,
    buffer: &mut [u8],
    remote: bool,
) -> Result<()> {
    let total = header.total();
    let mut done = temp.stream_position()?;
    let interrupted = if remote {
        Error::Offline
    } else {
        Error::Invalid
    };
    while done < total {
        work.check()?;
        let limit = buffer.len().min((total - done) as usize);
        let count = match reader.read(&mut buffer[..limit]) {
            Ok(0) => return Err(interrupted),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(interrupted),
        };
        temp.write_all(&buffer[..count])?;
        done += count as u64;
        work.progress(done, total);
    }
    if reader.read(&mut buffer[..1]).map_err(|_| interrupted)? != 0 {
        return Err(Error::Invalid);
    }
    Ok(())
}

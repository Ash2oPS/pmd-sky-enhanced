package org.skyfoundation.player;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Stable, complete GitHub releases only. Never fetch a URL supplied by release text. */
final class PlayerRelease {
    private static final String NUMBER = "(0|[1-9][0-9]{0,8})";
    private static final Pattern VERSION = Pattern.compile(NUMBER + "\\." + NUMBER + "\\." + NUMBER);
    static final String PLAYER = "sky-player.apk";
    final String version, first, second, sha256, address;
    final long size;

    private PlayerRelease(String repo, String version, String[] notes, JSONObject asset)
            throws JSONException {
        this.version = version;
        first = notes.length > 0 ? summary(notes[0]) : "";
        second = notes.length > 1 ? summary(notes[1]) : "";
        size = asset.getLong("size");
        sha256 = asset.getString("digest").substring(7);
        address = "https://github.com/" + repo + "/releases/download/v" + version + "/" + PLAYER;
    }

    private static String summary(String line) {
        String clean = line.replaceAll("[\\p{C}]", "").trim();
        return clean.length() <= 80 ? clean : clean.substring(0, clean.offsetByCodePoints(0,
                Math.min(80, clean.codePointCount(0, clean.length()))));
    }

    static boolean newer(String candidate, String current) {
        if (!VERSION.matcher(candidate).matches() || !VERSION.matcher(current).matches()) return false;
        String[] a = candidate.split("\\."), b = current.split("\\.");
        for (int i = 0; i < 3; ++i) {
            int diff = Integer.parseInt(a[i]) - Integer.parseInt(b[i]);
            if (diff != 0) return diff > 0;
        }
        return false;
    }

    static PlayerRelease parse(String repo, String local, JSONObject data) throws JSONException {
        String tag = data.optString("tag_name", "");
        if (!Boolean.FALSE.equals(data.opt("draft")) || !Boolean.FALSE.equals(data.opt("prerelease"))
                || !tag.startsWith("v") || !newer(tag.substring(1), local)) return null;
        JSONArray assets = data.getJSONArray("assets");
        JSONObject apk = null;
        boolean desktop = false;
        for (int i = 0; i < assets.length(); ++i) {
            JSONObject item = assets.getJSONObject(i);
            String name = item.getString("name");
            if (!PLAYER.equals(name) && !"sky-desktop.exe".equals(name)) continue;
            if (!"uploaded".equals(item.optString("state")) || item.optLong("size") <= 0
                    || item.optLong("size") > 512L * 1024 * 1024
                    || !item.optString("digest").matches("sha256:[0-9a-f]{64}")) return null;
            if (PLAYER.equals(name)) {
                if (apk != null) return null;
                apk = item;
            } else {
                if (desktop) return null;
                desktop = true;
            }
        }
        if (apk == null || !desktop) return null;
        String body = data.isNull("body") ? "" : data.getString("body");
        return new PlayerRelease(repo, tag.substring(1), body.split("\\r?\\n", 3), apk);
    }

    static PlayerRelease latest(String repo, String current) throws IOException, JSONException {
        HttpURLConnection c = connect(new URL("https://api.github.com/repos/" + repo
                + "/releases/latest"), 0);
        try {
            if (c.getResponseCode() == 404) return null;
            if (c.getResponseCode() != 200) throw new IOException();
            try (InputStream in = c.getInputStream()) {
                ByteArrayOutputStream body = new ByteArrayOutputStream();
                byte[] bytes = new byte[8192];
                for (int n; (n = in.read(bytes)) != -1;) {
                    if (body.size() + n > 256 * 1024) throw new IOException();
                    body.write(bytes, 0, n);
                }
                return parse(repo, current, new JSONObject(body.toString("UTF-8")));
            }
        } finally { c.disconnect(); }
    }

    interface Progress {
        boolean keepGoing(int percent);
    }

    private static HttpURLConnection connect(URL url, long offset) throws IOException {
        for (int i = 0; i < 5; i++) {
            String host = url.getHost();
            if (!"https".equals(url.getProtocol()) || url.getUserInfo() != null
                    || (url.getPort() != -1 && url.getPort() != 443)
                    || !("api.github.com".equals(host) || "github.com".equals(host)
                    || "release-assets.githubusercontent.com".equals(host)
                    || "objects.githubusercontent.com".equals(host))) throw new IOException();
            HttpURLConnection c = (HttpURLConnection) url.openConnection();
            boolean retain = false;
            try {
                c.setInstanceFollowRedirects(false);
                c.setConnectTimeout(8000);
                c.setReadTimeout(15000);
                c.setUseCaches(false);
                c.setRequestProperty("User-Agent", "SkyPlayer");
                c.setRequestProperty("Accept-Encoding", "identity");
                if (offset > 0) c.setRequestProperty("Range", "bytes=" + offset + "-");
                int code = c.getResponseCode();
                if (code != 301 && code != 302 && code != 303 && code != 307 && code != 308) {
                    retain = true;
                    return c;
                }
                String next = c.getHeaderField("Location");
                if (next == null) throw new IOException();
                url = new URL(url, next);
            } finally { if (!retain) c.disconnect(); }
        }
        throw new IOException();
    }

    // A resumed request must return the exact suffix or a complete replacement.
    boolean download(File file, Progress progress) throws IOException {
        long offset = file.length();
        if (offset == size) return true;
        if (offset > size) offset = 0;
        HttpURLConnection c = connect(new URL(address), offset);
        try {
            int code = c.getResponseCode();
            if (code == 200) offset = 0;
            else if (code != 206 || !("bytes " + offset + "-" + (size - 1) + "/" + size)
                    .equals(c.getHeaderField("Content-Range"))) throw new IOException();
            try (InputStream in = c.getInputStream()) { return copy(file, in, offset, progress); }
        } finally { c.disconnect(); }
    }

    boolean copy(File file, InputStream in, long offset, Progress progress) throws IOException {
        try (FileOutputStream stream = new FileOutputStream(file, offset != 0)) {
            byte[] bytes = new byte[65536];
            while (offset < size) {
                if (!progress.keepGoing((int)(100L * offset / size))) return false;
                int count = in.read(bytes);
                if (count < 0 || count > size - offset) throw new IOException();
                stream.write(bytes, 0, count);
                offset += count;
            }
            stream.getFD().sync();
            return true;
        }
    }

    boolean matches(File file) throws IOException {
        if (file.length() != size) return false;
        try (InputStream in = new FileInputStream(file)) {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] bytes = new byte[65536];
            for (int n; (n = in.read(bytes)) != -1;) digest.update(bytes, 0, n);
            byte[] hash = digest.digest();
            for (int i = 0; i < hash.length; ++i) {
                if ((hash[i] & 255) != Integer.parseInt(sha256.substring(2*i, 2*i+2), 16))
                    return false;
            }
            return true;
        } catch (NoSuchAlgorithmException impossible) { throw new IOException(impossible); }
    }
}

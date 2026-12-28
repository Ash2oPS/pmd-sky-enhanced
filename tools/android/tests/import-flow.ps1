# Host JVM tests only. No package, emulator, window or connected device.
param([switch]$PrepareOnly, [string]$Image, [string]$ExpectedSha256)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../../..").Path
$work = Join-Path $root 'target/import-flow'
$g = Join-Path $HOME '.gradle/caches/modules-2/files-2.1'
$engine = (Get-ChildItem "$env:ProgramFiles/Unity/Hub/Editor/*/Editor/Data/PlaybackEngines/AndroidPlayer" -Directory | Sort-Object FullName -Descending | Select-Object -First 1).FullName
$jdk = if ($env:JAVA_HOME) { $env:JAVA_HOME } else { Join-Path $engine 'OpenJDK' }
$sdk = if ($env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT } else { Join-Path $engine 'SDK' }
$android = Join-Path $sdk 'platforms/android-36/android.jar'
$runtime = Join-Path $HOME '.m2/repository/org/robolectric/android-all-instrumented/15-robolectric-13954326-i7'
$jar = Join-Path $runtime 'android-all-instrumented-15-robolectric-13954326-i7.jar'
New-Item $work -ItemType Directory -Force | Out-Null
if (!(Test-Path $jar) -or !(Test-Path $android)) { throw 'Android 36 SDK or cached Robolectric API 35 missing' }

# Only the two AAR classes archives need extraction. The existing dependency
# caches and framework JARs remain read-only.
function Get-Archive([string]$Group,[string]$Module,[string]$Version,[string]$Ext='jar') {
    $artifact = Get-Item "$g/$Group/$Module/$Version/*/$Module-$Version.$Ext" -ErrorAction SilentlyContinue
    if (@($artifact).Count -ne 1) { throw "Missing or ambiguous $Group/$Module/$Version" }
    $artifact.FullName
}
$libs = @(
    foreach ($module in 'annotations','junit','nativeruntime','pluginapi','plugins-maven-dependency-resolver','resources','robolectric','sandbox','shadowapi','shadows-framework','utils','utils-reflector') {
        Get-Archive org.robolectric $module '4.16'
    }
    Get-Archive org.robolectric nativeruntime-dist-compat '1.0.18'
    Get-Archive junit junit '4.13.2'
    Get-Archive org.hamcrest hamcrest-core '1.3'
    Get-Archive javax.annotation javax.annotation-api '1.3.2'
    Get-Archive javax.inject javax.inject '1'
    Get-Archive org.bouncycastle bcprov-jdk18on '1.81'
    Get-Archive org.conscrypt conscrypt-openjdk-uber '2.5.2'
    Get-Archive org.yaml snakeyaml '2.4'
    Get-Archive com.almworks.sqlite4java sqlite4java '1.0.392'
    Get-Archive com.ibm.icu icu4j '77.1'
    Get-Archive com.google.auto.value auto-value-annotations '1.11.0'
    Get-Archive com.google.errorprone error_prone_annotation '2.41.0'
    Get-Archive com.google.guava guava '33.3.1-jre'
    Get-Archive com.google.testparameterinjector test-parameter-injector '1.18'
    Get-Archive com.google.guava failureaccess '1.0.3'
    Get-Archive org.jetbrains.kotlin kotlin-stdlib '2.2.20'
    foreach ($module in 'asm','asm-tree','asm-commons','asm-util','asm-analysis') {
        Get-Archive org.ow2.asm $module '9.9'
    }
    foreach ($aar in @((Get-Archive androidx.test monitor '1.8.0' aar),(Get-Archive androidx.test.espresso espresso-idling-resource '3.7.0' aar))) {
        $zip = [IO.Compression.ZipFile]::OpenRead($aar)
        try {
            $out = Join-Path $work (([IO.Path]::GetFileNameWithoutExtension($aar)) + '.jar')
            if (!(Test-Path $out)) {
                [IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry('classes.jar'),$out)
            }
            $out
        } finally { $zip.Dispose() }
    }
)
$compile = ($libs + $android) -join ';'
$run = ($libs + $jar) -join ';'
if ($PrepareOnly) {
    return [PSCustomObject]@{Jdk=$jdk; Compile=$compile; Run=$run; Runtime=$runtime; Work=$work}
}

$options = @('--add-opens=java.base/java.io=ALL-UNNAMED', '-Drobolectric.offline=true',
    "-Drobolectric.dependency.dir=$runtime", "-Djava.io.tmpdir=$work")
if ($Image -or $ExpectedSha256) {
    if (!$Image -or $ExpectedSha256 -notmatch '^[a-fA-F0-9]{64}$' -or
            (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) { throw 'Input mismatch' }
    $options += "-Dsky.test.image=$((Resolve-Path -LiteralPath $Image).Path)"
}
$classes = Join-Path $work 'classes'
New-Item $classes -ItemType Directory -Force | Out-Null
$sources = @(Get-ChildItem "$root/apps/android-player/src/*.java" -File | Select-Object -ExpandProperty FullName)
& "$jdk/bin/javac.exe" -encoding UTF-8 -cp $compile -d $classes @sources "$PSScriptRoot/ImportFlowCheck.java"
if ($LASTEXITCODE) { throw 'JVM test compilation failed' }
$native = Join-Path $work 'native'
& cargo build --manifest-path "$root/Cargo.toml" --locked --offline --release -p sky-player --lib --target-dir $native
if ($LASTEXITCODE) { throw 'Windows JNI build failed' }
$options += "-Djava.library.path=$native/release"
& "$jdk/bin/java.exe" @options -cp "$classes;$run" org.junit.runner.JUnitCore org.skyfoundation.player.ImportFlowCheck
if ($LASTEXITCODE) { throw 'Import flow check failed' }
if ($Image -and (Get-FileHash -LiteralPath $Image).Hash -ne $ExpectedSha256) { throw 'Input changed' }

# SardiniaGuesser 1.0.0-rc.2

## Desktop prerelease

**Italiano** — Scopri i 377 comuni della Sardegna in cinque modalità. Inizia da una subregione in Storica. Record e progressi della modalità Istituzionale restano disponibili. Indietro ora chiede conferma prima di abbandonare una partita. Per trasferire i progressi esporta il file dalle impostazioni prima di rimuovere l’app. Lo ZIP Windows richiede WebView2. L’APK ARM64 è destinato alle prove.

**English** — Explore Sardinia’s 377 municipalities across five modes. Try a single subregion in Historical first. Administrative retains existing records. Back now asks before you leave a game. Export your profile from Settings before removing the app. The Windows ZIP requires WebView2. The ARM64 APK is for testing.

[GitHub prerelease](https://github.com/gabrielezed/SardiniaGuesser/releases/tag/v1.0.0-rc.2) at 0ca6f14 includes the Windows ZIP, Linux AppImage and SHA256SUMS.txt. Keep Android test and upload packages private.

## Build and inspect

Use the [desktop build guide](development.md) and PowerShell 7 from the repository root. Add SDK Platform 36 and Build Tools 35.0.0 with already accepted terms. Keep JDK 17, NDK 27.0.12077973 and Dioxus 0.7.10. The isolated Gradle home fetches Gradle 9.1.0 and Android dependencies on first use. Check [target requirements](https://support.google.com/googleplay/android-developer/answer/11926878) and [AGP compatibility](https://developer.android.com/build/releases/about-agp) again before submission.

~~~powershell
cargo fetch --locked
pwsh -NoProfile -File tools/Build-Windows.ps1
pwsh -NoProfile -File tools/Build-Android.ps1
Get-FileHash .local/playtest/m5/*.zip,.local/playtest/m5/*.apk,.local/playtest/m5/*.aab
~~~

Windows uses cargo rustc with the SDK resource compiler for ICO and version info. The ordinary dx desktop build supplies its own PE resources. Use the script for distribution. Extract the entire ZIP. Maps, UI and window icon are embedded. If missing, install [WebView2 Evergreen](https://developer.microsoft.com/microsoft-edge/webview2/). SmartScreen may flag an unsigned EXE. Verify provenance and hashes and retain system protections.

Android keeps the M4 application ID, min 24 and target/compile 36. Increment code 3 in tools/android/init.gradle for the next upload. Also update Cargo.toml, Windows numeric FILEVERSION and PRODUCTVERSION and release notes. The project-scoped Gradle hook adapts the generated template before configuration, pins AGP 8.9.2, supplies the Activity and resources, and leaves shrinking off pending JNI testing. The APK uses optimized Rust and debug signing. The AAB uses the release variant. Both ship only ARM64. Preserve the existing development signer. Plain dx debug remains available for development but omits RC customizations. Review generated template changes before upgrading dx.

Inspect the actual files with aapt dump badging, apksigner verify --verbose --print-certs, zipalign -c -P 16 -v 4, and bundletool validate, dump manifest and dump config. Extract libmain.so from each and check every LOAD with NDK llvm-readelf -lW. See [16 KB guidance](https://developer.android.com/guide/practices/page-sizes). Retest on 16 KB hardware before publishing.

## Play Console checklist · checked 2026-12-17

1. The developer account exists. Confirm its type and complete [identity and contact verification](https://support.google.com/googleplay/android-developer/answer/10841920) in Console. For a [device verification task](https://support.google.com/googleplay/android-developer/answer/14316361), the owner signs in to the Play Console mobile app with the same account on a physical, non-rooted Android 10+ phone and follows the Home task.
2. [Create the game](https://support.google.com/googleplay/android-developer/answer/9859152) if absent. Choose default language (Italian suggested), category, countries and pricing with the owner. Confirm the permanent package io.github.gabrielezed.sardiniaguesser before uploading. Complete policy declarations, app access, ads, content rating, intended audience, Data safety and applicable regional forms. Approve notices, public privacy URL and support contact. Rebuild Android with the published notice before production.
3. Enter SardiniaGuesser, short and full descriptions below for Italian and English. Upload the icon, feature graphic and localized screenshots. Verify actual Android captures against [preview rules](https://support.google.com/googleplay/android-developer/answer/9866151) and inspect both language previews.
4. After authorization configure Play App Signing and sign a copy with the upload key as below. Code 3 can be used for testing if unused. For final 1.0.0 update version fields and use a code higher than every prior upload. Rebuild with Build-Android.ps1 from the reviewed commit. Repeat package checks, including [API 36](https://support.google.com/googleplay/android-developer/answer/11926878), ABI, alignment and upload certificate. Test the actual final bundle before promoting it unchanged.
5. [Internal testing](https://support.google.com/googleplay/android-developer/answer/9845334) is optional. Create the track release with the signed AAB and localized notes, add testers and feedback contact, roll out privately after approval and share the opt-in link. Verify Play installation, offline startup, restore and the physical checklist. Review pre-launch reports.
6. Set up closed testing with its own eligible list and opt-in link. Internal participants must leave internal testing before joining closed testing. For [personal accounts created after 13 November 2023](https://support.google.com/googleplay/android-developer/answer/14151465), keep at least 12 testers continuously opted in for at least 14 days. Recruit extra participants, track real use, feedback, fixes and retests. Internal days do not count.
7. When eligible, apply from Dashboard for production access if required. Describe recruitment, engagement, feedback, intended audience, value and readiness. Wait for approval or complete further testing requested by Google. Check countries, both listings and all policy tasks. With separate owner approval [prepare the production release](https://support.google.com/googleplay/android-developer/answer/9859348), submit changes for review and control publication with managed publishing where available. Monitor Android vitals and feedback.

## Production signing · owner only

Follow [Play App Signing](https://developer.android.com/studio/publish/app-signing). With owner approval, create a dedicated upload key using Android Studio or JDK keytool outside the checkout. Use a unique alias, RSA 3072 and a validity period covering planned updates. Store passwords in a secret manager and keep a separate encrypted recovery copy. Record certificate fingerprints. Enrol in Play App Signing, choose the app signing key with the owner and register the public upload certificate. The upload key authenticates submissions. Play signs installed APKs with the app signing key.

After approval, use the JDK prompts on a trusted host. Supply paths and alias through session variables. Keep credentials out of arguments, logs and Git. Never sign the only copy.

~~~powershell
jarsigner -keystore $env:UPLOAD_STORE -signedjar $env:SIGNED_AAB $env:UNSIGNED_AAB $env:UPLOAD_ALIAS
if ($LASTEXITCODE) { throw 'Signing failed' }
jarsigner -verify -verbose -certs $env:SIGNED_AAB
keytool -printcert -jarfile $env:SIGNED_AAB
~~~

Compare fingerprints before internal testing. A debug install cannot normally be updated with a differently signed APK. Update M4 with the matching RC test signer first. Export to an independent location, verify import preview and test restoration on another installation before uninstalling. Do not rely on device migration.

## Privacy and Data safety review

The [bilingual notice](privacy.html) is embedded locally. Confirm controller, contact, retention, support and hosting before supplying a public URL. Review [Data safety definitions](https://support.google.com/googleplay/android-developer/answer/10787469) for each distributed variant. Working inventory follows.

- App activity includes local responses, timestamps, pseudorandom game IDs, preferences and derived performance. No account, device identifier, location access, analytics SDK, ads or developer-operated destination was identified in app logic. User-initiated exports go to a chosen provider, which may sync files. External links open third-party content.
- Delete the history and recovery slot in Settings. Clear origin data for preferences. On Windows the WebView2 directory is under local application data in SardiniaGuesser/WebView2. Delete external copies separately. Android allowBackup is false. [Some OEM transfers](https://developer.android.com/identity/data/autobackup) may still operate.
- INTERNET remains pending an on-device comparison without it. Dioxus routes a synthetic HTTP(S) origin into Wry. Local content alone does not establish that the permission can safely be removed. AndroidX adds a signature permission for dynamic receivers, a private Startup provider (emoji, lifecycle and profile installer), and a DUMP-protected exported profile receiver. The launcher is exported. No general file permissions. Document access requires an updated WebView supporting WEB_MESSAGE_LISTENER.
- Before completing the form, inspect release traffic on hardware including WebView, external links and provider behavior. Confirm collection, sharing exceptions, encryption in transit and deletion answers with the owner. No definitive declaration has been made.

## Attribution and rights

[ISTAT attribution and transformations](../data/README.md) apply to the map and derived branding. Art further dissolves the conventional territories, simplifies coastlines, omits minor components and highlights Gallura. The source geometry remains unchanged. Run python tools/brand.py with Pillow 13.0.0, Shapely 2.2.0, resvg-py 0.5.0 and Arial installed. System UI fonts and hand-authored SVG controls are used in game. No font files are bundled. Confirm artwork rights before commercial publication.

The locked Cargo desktop/mobile metadata inventory includes MIT, Apache-2.0, BSD, ISC, Unicode, Zlib and MPL-2.0 terms. Check target-specific cargo tree output before attributing build-only packages such as CSS tooling. Review MPL source access for any shipped covered code, Rust copyright notices and the Gradle releaseRuntimeClasspath including AndroidX, Kotlin and Material. The Windows CSV is a metadata inventory. Final redistribution notices remain a release gate. Recommend MIT for original code for straightforward reuse and low maintenance, subject to owner approval. Data and third-party rights remain separate.

## Google Play copy · draft

[Artwork](../branding) includes a 512 × 512 icon, 1024 × 500 feature graphic and [screens](../branding/screens). Run python tools/store-screens.py after the Firefox Learning suite. These are unretouched 390 × 780 app views using a synthetic learning history. Replace or verify against Android before submission. See [Play preview requirements](https://support.google.com/googleplay/android-developer/answer/9866151).

### Italiano

**Breve** — Impara i 377 comuni della Sardegna con quiz e un atlante offline.

**Completa** — Dove si trova Sennori? Quali comuni confinano con Sassari? Scegli una zona e cerca sulla mappa il territorio indicato. Inizia in Storica scegliendo una delle 42 subregioni convenzionali. In Istituzionale scegli province e città metropolitane. Con Subregioni riconosci le aree stesse e con Confini trovi i comuni vicini.

La quinta modalità, Studio, è un atlante interattivo senza punteggio. Cerca un nome, esplora i dintorni e torna sui tuoi errori dalla mappa della padronanza. Segui i progressi fra i 377 comuni anche offline. Puoi trasferire le partite con un file JSON.

### English

**Short** — Learn Sardinia’s 377 municipalities with quizzes and an offline atlas.

**Full** — Where is Sennori? Which municipalities border Sassari? Pick an area and find each named territory on the map. Start with one of 42 conventional areas in Historical. Choose provinces and metropolitan cities in Administrative. Identify the areas themselves in Subregions and find neighbouring municipalities in Borders.

The fifth mode, Study, is an interactive atlas without a score. Look up a place, explore its neighbours and revisit mistakes from the mastery map. Track your progress across all 377 municipalities offline and transfer your games with a JSON file.

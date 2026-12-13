// Kodesignering af Skal.exe og installeren (fjerner Windows SmartScreens "ukendt udgiver").
// Tauri kalder scriptet for hver fil, der skal signeres. Uden SKAL_SIGN_CMD gør det intet,
// så build virker også uden certifikat.
//
// SKAL_SIGN_CMD er kommandoen med %1 i stedet for filen, fx med et certifikat i Windows' lager:
//   signtool sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /a "%1"
// eller Azure Trusted Signing:
//   signtool sign /v /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib "C:\...\Azure.CodeSigning.Dlib.dll" /dmdf "C:\...\metadata.json" "%1"
import { execSync } from 'node:child_process';

const file = process.argv[2];
const cmd = process.env.SKAL_SIGN_CMD;
if (!cmd) {
  console.log(`sign: SKAL_SIGN_CMD er ikke sat - ${file} signeres ikke`);
  process.exit(0);
}
execSync(cmd.replaceAll('%1', file), { stdio: 'inherit' });

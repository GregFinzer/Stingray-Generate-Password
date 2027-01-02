#define AppName "Stingray Generate Password"

[Setup]
AppId=io.github.GregFinzer.StingrayGeneratePassword
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Greg Finzer
AppPublisherURL=https://gregfinzer.github.io/Stingray-Generate-Password/
VersionInfoVersion={#AppVersion}.0
MinVersion=10.0
ArchitecturesAllowed={#Architecture}
ArchitecturesInstallIn64BitMode={#Architecture}
PrivilegesRequired=lowest
DefaultDirName={userpf}\{#AppName}
DisableProgramGroupPage=yes
SetupIconFile=portableapps\appicon.ico
UninstallDisplayIcon={app}\appicon.ico
OutputBaseFilename=Stingray-Generate-Password-Windows-{#Cpu}-Installer

[Files]
Source: "{#Stage}\{#AppName}.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "portableapps\appicon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#AppName}.exe"; IconFilename: "{app}\appicon.ico"

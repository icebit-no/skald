Skald for Windows

Norsk diktering på maskinen din: hold høyre Ctrl, snakk, og slipp. Teksten settes inn der
markøren er. Talemodellene er laget av Nasjonalbiblioteket og kjører her, på maskinen.
Ingenting sendes fra maskinen.


Kom i gang

1. Start Skald fra Start-menyen, eller skald.exe i mappen. Første gang åpner «Kom i gang med
   Skald», som laster ned talemodellen (3,1 GB) og lar deg prøve.
2. Hold høyre Ctrl, snakk, og slipp. Ctrl+Win+X starter og stopper et håndfritt opptak.
3. ᚨ i systemstatusfeltet har menyen: mikrofon, siste tekster, skriftspråk og innstillinger.
   Kenningar ligger under Talemodell i innstillingene.


Skjermkortet

Skald regner på skjermkortet med Vulkan, som driverne fra NVIDIA, AMD og Intel har med seg.
Uten en skjermkortdriver med Vulkan regner talemodellen på prosessoren og bruker lengre tid.
Under «Om» i innstillingene står det hva talemodellen regner på.


Det Skald trenger

- Windows 10 eller 11, 64-bit.
- Microsoft Visual C++ Redistributable for Visual Studio 2015–2022 (x64). De fleste maskiner
  har den allerede; ellers lastes den ned fra Microsoft:
  https://aka.ms/vs/17/release/vc_redist.x64.exe


Vinduer som kjører som administrator

Windows lar ikke Skald sette inn tekst i et vindu som kjører som administrator, og Skald
hører ikke tasten mens et slikt vindu er foran. Teksten ligger da i «Siste tekster».


Nye versjoner

Under «Om» i innstillingene er det én bryter for nye versjoner.

- Installert med Skald-…-setup.exe eller winget, eller pakket ut i en mappe du kan skrive i
  (ikke under Programfiler), heter den «Oppdater Skald automatisk»: Skald ser etter en ny
  versjon én gang om dagen, laster den ned fra GitHub, sjekker signaturen og bytter til den
  når Skald starter på nytt, avsluttes eller ikke er i bruk.
- Installert med Scoop heter den «Se etter nye versjoner»: Skald sier fra om en ny versjon,
  og du oppdaterer med scoop update skald.

Slått av går Skald aldri på nettet av seg selv. «Se etter ny versjon nå» spør når du vil, og
der Skald oppdaterer seg selv, laster «Oppdater nå» ned versjonen den fant.


Kommandolinjen

skald.exe er også kommandolinjen, for deg og for KI-agenter. skald --help viser kommandoene.
skald.com ved siden av er det PowerShell og cmd starter når du skriver skald: det kjører
skald.exe og venter på det, så svaret og exit-koden kommer i terminalen.
Skald-…-setup.exe legger mappen til i PATH når «Legg skald til i PATH» er på, så en ny
terminal finner skald.


Avinstallere

Installert med Skald-…-setup.exe: velg Skald under Innstillinger › Apper, og Avinstaller.
Det sletter også talemodellene, som ligger i %LOCALAPPDATA%\Skald\models.

Pakket ut fra zip-filen: slett mappen. Talemodellene blir liggende i
%LOCALAPPDATA%\Skald\models til du sletter dem.

Uansett blir innstillingene i %APPDATA%\Skald og historikken i %LOCALAPPDATA%\Skald
liggende til du sletter dem.


Lisens

Skald er fri programvare med åpen kildekode under MIT-lisensen (LICENSE.txt). Talemodellene
er laget av Nasjonalbiblioteket og har Apache 2.0-lisens. Det andre Skald bygger på, står i
THIRD-PARTY-NOTICES.txt.

https://skald.icebit.app
https://github.com/icebit-no/skald

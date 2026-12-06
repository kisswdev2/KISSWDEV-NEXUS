# NEXUS 1.2 Experimental – Smart GPU Edition

Update peste sursa 1.1; pastreaza target si cache-ul. Backup inainte. Ruleaza BUILD-NEXUS.cmd.

Profiluri noi: boost30 (VRS adaptiv), mem30 (boost30 + upstream soft RAM trim), turbo30 (VRS fix 2x2 + soft trim + ambient redus), trace30 (profilare GPU per pipeline, diagnostic cu overhead), smooth60 (boost30 + DLSS FG 2x, optional; FPS afisat nu FPS nativ). Niciun profil nu garanteaza 30 sau 60 FPS.

NEXUS 1.2 VRS in HUD: rata selectata / numarul de scope-uri aplicate in ultima fereastra de aproximativ o secunda. PENDING = niciun draw eligibil verificat inca; UNSUPPORTED = capabilitate indisponibila. Zero scope-uri inseamna ca nu exista aplicari in acea fereastra (inclusiv 1x1). Rata se schimba numai pentru draw-urile eligibile deja definite in 1.1; nu este culling sau reducere de geometrie. GPU busy este estimarea cozii host. 2 ferestre lente cu GPU ocupat ridica shading rate; 5 ferestre cu headroom il reduc.

Soft RAM trim este cod upstream existent (ramtrim.rs), nu un allocator nou; poate provoca page faults si nu reduce commit-ul. turbo30 poate intuneca imaginea. trace30 produce linii `card pipeline`/`card program`, poate incetini jocul; foloseste-l doar pentru diagnostic. Build UNKNOWN nu este rezolvat; verificarile hash si octeti raman active. Nu am schimbat shaders sau skip-uri de draw arbitrare.

Exemplu: powershell -ExecutionPolicy RemoteSigned -File ".\PLAY-NEXUS.ps1" -GameExe "C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe" -Profile boost30 -ResetProfile

Verifica scriptul si deblocheaza doar fisierul propriu daca Windows il marcheaza ca descarcat. Testeaza aceeasi ruta cu cache cald si FG off; compara CSV. Trimite si logul cu NEXUS 1.2 VRS window si, pentru trace30, card program/pipeline.

Validare locala: arhiva/diff, verificari statice de profiluri. Rust/Windows build si test GPU indisponibile in mediul de creare. Testele Rust pentru controller sunt incluse, dar neexecutate.

---

# KISSWDEV NEXUS 1.1 — Anti-Stutter Experimental

## Ce este nou
- **Host VRS Tier 1**: implementare Rust pe D3D12, independentă de hashul jocului. Rate 1x2/2x1/2x2. Verifică suportul GPU, aplică numai pe candidați opaci cu depth write, un singur sample, fără blending/logic op/UAV writes, viewport >=640x360, fără layout skinned cunoscut. Revine la 1x1 imediat după draw. Direct draws, mesh direct și indirecte negrupate; nu schimbă geometria, nu este frustum/occlusion culling și nu accelerează direct compute. Filtrul nu identifică perfect toate materialele; artefactele sau costul suplimentar sunt posibile. Dezactivare: `DARNER_NEXUS_VRS=off`.
- **Upload Guardian**: revizuiește controllerul v1.0. Ia în calcul RAM fizică liberă, presiunea VRAM și așteptările GPU; RAM puțină singură nu forțează mutarea uploadurilor în coada principală. Intrare rapidă, recuperare după 5 ferestre, praguri 12/8 MiB și 20/33 ms pentru admiterea COPY. Nu eliberează RAM activă și nu este un allocator nou.
- **Frame Doctor**: analizează CSV-urile reale, cadre lente, timpi de așteptare, pipeline, texturi, RAM și VRAM. Nu pretinde cauzalitate dintr-un singur cadru.
- **Settings persistence**: F1 nu mai este suprascris la fiecare pornire a aceluiași profil v1.1; schimbarea profilului sau `-ResetProfile` resetează explicit și face backup. Snapshot al setărilor lângă CSV. Cache/SDK rămân în același director NEXUS.
- **Hotfix E0433**: `eprintln!` în loc de `tracing::warn!` în aplicație; loghează hashul real. Patch-urile Hydra v1.0 rămân condiționate de hash și octeți. Nu se forțează pe BUILD UNKNOWN.

## Update peste v1.0 (recomandat)
1. Închide jocul. Fă o copie a folderului proiectului (sau cel puțin a `target\release\darner.exe` și a sursei modificate).
2. Extrage `KISSWDEV-NEXUS-1.1-UPDATE.zip` direct în folderul existent `KISSWDEV-NEXUS-1.0`, cu overwrite pentru fișierele din arhivă. Nu șterge `target`, cache-ul, SDK-urile sau save-urile.
3. Rulează `BUILD-NEXUS.cmd` (release). Cargo poate reutiliza dependențele, dar rendererul și linkingul se refac. Pentru instalare curată există și arhiva Source completă. Nu conține EXE compilat.
4. Din PowerShell, în folderul proiectului (după inspectarea scriptului, dacă Windows îl blochează, deblochează doar acel script):
```powershell
Unblock-File -Path '.\PLAY-NEXUS.ps1'
powershell -ExecutionPolicy RemoteSigned -File '.\PLAY-NEXUS.ps1' -GameExe 'C:\Games\Grand Theft Auto VI\game\game_scarlett_master.exe' -Profile gpu30 -ResetProfile
```

## Profiluri și teste
Toate: Series S, output 1080p implicit, FG off, cap 30, VRAM 6400 MiB planificat, half textures. Nu reprezintă limite fizice garantate.
- `stable30`: controller nou, VRS off, 540p intern. Referință pentru v1.1.
- `gpu30`: identic cu stable30 + VRS 1x2. Test recomandat inițial.
- `gpu30max`: identic cu gpu30, dar VRS 2x2; mai agresiv, posibilă pierdere vizuală.
- `stream30`: gpu30 + opțiuni upstream de cap al pasului texturilor 12 ms și catch-up off; poate reduce vârfurile, dar poate întârzia texturile. Nu este o limită hard real-time.
- `light30`: gpu30 + ambient/air estimate off; imaginea poate fi mai întunecată.
- `maxfps`: profilul vechi 360p, VRS off; 360p poate produce artefacte upstream.
- `baseline`: fără controller și patch-uri NEXUS, VRS off. `adaptive`: controller fără patch-uri de titlu, VRS off.

Pentru comparație rulează întâi `stable30`, apoi `gpu30`, cu `-ResetProfile` la fiecare. Aceeași zonă și traseu, cache încălzit, 120 secunde de gameplay, fără pauză sau F1 restart, FG off. Nu amesteca mai multe modificări simultan. Dacă VRS are artefacte, revino la stable30. Caută `NEXUS VRS capability` și `nexus_vrs_scopes` (număr cumulativ de apeluri cu VRS; dacă rămâne zero, nu s-a aplicat). `NEXUS adaptive upload tier` arată schimbări ale controllerului. `unsupported title hash` înseamnă că patch-urile de titlu au fost omise.

CSV: `%LOCALAPPDATA%\KISSWDEV-NEXUS\benchmarks`. Trimite CSV și logul PowerShell. Cu Python 3:
```powershell
python .\nexus\frame_doctor.py 'C:\...\gpu30.csv' --start 60 --end 180
```
Alege intervalul real de gameplay. GPU timestamps au întârziere, contoarele CPU se suprapun. Nu compara meniuri cu gameplay. Ținta: 30 FPS, 1% low >=28 FPS, p99 <=35.7 ms; nu sunt rezultate obținute.

## Validare și limitări
v1.0 a compilat pe Windows după hotfix-ul utilizatorului și a randat 29.7–30 FPS în interior, 24–27.5 FPS în captura exterioară, cu dropuri raportate la 10–20 FPS. v1.1 a fost integrat și verificat static; analyzerul Python testat sintetic. Rust/Cargo/Windows SDK și GPU Windows nu sunt disponibile aici: nu există build v1.1 verificat, teste Rust executate sau benchmark real. Nu promitem 30 FPS stabil. Nu sunt implementate dynamic resolution live, predictive camera streaming, frustum/occlusion culling sau SSD cache nou. Nu se dezactivează verificările de hash. Nu sunt incluse fișiere de joc, DLL-uri comerciale sau LimberDev. Utilizează numai fișiere la care ai drept de acces.

GPL-3.0-or-later; păstrate licența, CREDITS și sursa Darner 2026.12.04.01. Adaptări Hydra din sursa furnizată; vezi `nexus/UPSTREAM-HYDRA-NOTICE.md`. `NEXUS-1.1-CHANGES.patch` este delta față de v1.0. `NEXUS-CHANGES.patch` rămâne istoricul v1.0.

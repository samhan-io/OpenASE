# OpenASE Roadmap

Goal: one open-source browser for the classic online games that still have
players, with the look and feel of The All-Seeing Eye.

OpenASE is written in Rust (`rust/`). The first Python prototype was retired
in v0.6; it remains in the git history.

## v0.1 — Quake 3 browsing (done)

- Quake 3 master discovery and `getstatus` queries
- Colored server and player names (`^1`, `^A`, `^xRRGGBB`)
- Python (Tkinter) and Rust (egui) versions, GitHub Pages site

## v0.2 — Usable by anyone (done)

- [x] Built-in game catalog (`rust/src/games.json`) replacing `filters.txt`
- [x] Real ping, plus ASE's Flux and PL from several samples per server
- [x] Several masters per game, queried in parallel and merged
- [x] Sort ascending/descending; window, panel and column sizes remembered
- [x] CI on GitHub Actions (fmt, clippy, tests on Windows, Linux and macOS)
- [x] Windows build attached to a GitHub Release when a `v*` tag is pushed

## v0.3 — The id Tech 3 family (done)

- [x] Urban Terror, OpenArena, Wolfenstein: Enemy Territory
- [x] Call of Duty 1, 2 and 4
- [x] Per-game badges and game type names (FFA, CTF, Search and Destroy...)

## v0.4 — The ASE experience (done)

- [x] ASE layout: filter tree, Ping/Flux/PL columns, Friends / Players / Rules panes
- [x] Favorites and recently played servers, Add server
- [x] Join with double-click or Enter (`+connect`, mod, name, password, config)
- [x] Friends list, Friends pane, notice and sound when a friend is found
- [x] Find player across scanned servers
- [x] Auto-refresh of the selected server
- [x] Filters by map, mod, version and per-game settings (Kill Cam, PunkBuster...)
- [x] Options: Network, Events, Games with Auto-Search

## v0.5 — More engines (done)

- [x] Unreal Tournament 99 (GameSpy protocol, 333networks master)
- [x] Counter-Strike 1.6 (Valve A2S queries, Steam Web API list)
- [x] Protocol layer: a new Quake 3, GameSpy or A2S game is a `games.json` entry

## v0.6 — The full ASE feel (done)

- [x] Location column and country filter (DB-IP GeoIP, monthly download)
- [x] Favorites1..8, Friends1..4 groups, Special lists, LAN servers
- [x] Custom filters with rules and color filters
- [x] File menu: profile export/import, server list save/import, update check
- [x] First-run setup wizard, Filter menu shortcuts (Ctrl+E/D/Q), Help menu
- [x] New website with manual

## v0.7 — More classics (done)

- [x] Star Wars Jedi Knight II: Jedi Outcast, Jedi Academy, Return to Castle Wolfenstein
- [x] Team Fortress Classic and Day of Defeat (Steam list)
- [x] Linux AppImage, smaller release binaries, CI and builds on Windows, Linux, macOS
- [x] `CONTRIBUTING.md` with a guide to adding a game, issue and pull request templates
- [x] Auto-Search finds native Linux and macOS game binaries
- [x] Python prototype retired

## v0.8 — Back to the full ASE list (done)

- [x] 59 games, up from 14: every ASE game with a master that still answers
- [x] Steam: Half-Life, Condition Zero, Opposing Force, Deathmatch Classic, Ricochet, CS:Source, DoD:Source, HL2:DM
- [x] Call of Duty: United Offensive, Elite Force, Soldier of Fortune 2 (community masters)
- [x] Quake 2 and QuakeWorld protocols: QuakeWorld, Quake 2, Kingpin
- [x] 20 GameSpy v1 games from 333networks and OpenSpy (Unreal, Deus Ex, MOHAA family, Vietcong, BF1942...)
- [x] Unreal Engine 2 protocol and master: UT2003, UT2004
- [x] The ASE query protocol and the Multi Theft Auto master
- [x] GameSpy v2/v3 queries and the encrypted server browsing master: BF2, BF Vietnam, Halo, SWAT 4, Tribes: Vengeance, F.E.A.R., Star Wars: Battlefront
- [x] Packet loss no longer counts rate-limited or unsupported ping requests

## v0.9 — Their own protocols and a French interface (done)

- [x] 70 games, up from 59, 15 query protocols, 46 master servers
- [x] Starsiege: Tribes (binary query, two UDP masters) and Tribes 2 (TribesNext HTTP list)
- [x] DOOM 3 and Quake 4 (id Tech 4 `getInfo`, `getServers` masters)
- [x] Soldier of Fortune (GameSpy v1 from 333networks, errorist.eu and OpenSpy)
- [x] Savage: The Battle for Newerth (Savage DRX list) and Rainbow Six 3: Raven Shield (OpenRVS list, query port = game port + 1000)
- [x] Ghost Recon and The Sum of All Fears, demos included (queries only: Add server and LAN)
- [x] English and French interface (Options > General > Language)
- [x] Customizable toolbar, per-friend sounds, Colors tab in Options
- [x] Server names in UTF-8 or Windows-1251 display correctly, dialog windows are no longer stretched

## Every game from the original ASE

The original All-Seeing Eye knew 175 games, demos included. All of them are on
this roadmap, however old: a dead master server only means no automatic list.
Each game gets, in order:

1. **Server queries**, so servers work by Add server, Favorites, imported lists
   and LAN broadcast, even with no master at all.
2. **A server list** from whatever master still answers: the original one,
   a community revival (333networks, OpenSpy, BF2Hub, dpmaster...) or Steam.
3. **Join and Auto-Search** (install folder detection, command line).

Games are grouped by query protocol. `[x]` means OpenASE can query servers
for the game. The **Legacy games** section contains entries whose protocols
still need verification, including demos and older editions.

### Already supported protocols: Quake 3, GameSpy v1, Valve A2S

- [x] Quake 3: Arena
- [x] Call of Duty, Call of Duty 2
- [x] Call of Duty: United Offensive
- [x] Return to Castle Wolfenstein
- [x] Wolfenstein: Enemy Territory
- [x] Separate the Enemy Territory Map Test from retail ET and OpenArena.
  [Local UDP tests](rust/tests/et_map.rs) require protocol 71–80 and an ET signature.
- [ ] Check the signature against a real Map Test installation.
- [x] Jedi Knight II, Jedi Academy
- [x] ST: Elite Force
- [x] Star Trek: Elite Force II (HaZardModding and SFU masters)
- [x] Soldier of Fortune 2 and SoF2 MP Test. On 2026-12-16 the 1fx master
  (master.1fxmod.org:20110) listed six protocol 2001 servers. All six
  answered OpenASE status queries on mp_shop. A local V1.02t dedicated
  server also answered. The Windows MP Test client crashed during startup
  before joining (Application Error events 1000, 2026-12-16).
- [ ] Verify actual client connections to the MP Test and the new demos.
  The [demo tests](rust/tests/demo_status.rs) use local UDP fixtures.
- [x] Medal of Honor: Allied Assault multiplayer demo, direct and LAN queries
  ([UDP tests](rust/tests/source_moh.rs)). On 2026-12-17 the original Windows
  demo server (build Dec 12 2001) answered OpenASE twice on 127.0.0.1:12203.
  It returned dm/mohdm6, Team-Match, 0/4 players and 34 rules. The query
  needs direction byte 2 and the reply uses 1. Protocol 6 alone also matches
  retail, so check the build and echoed challenge. No public list verified.
- [x] Medal Of Honor (Allied Assault), Spearhead, Breakthrough
- [x] Breakthrough Demo by address and LAN. On 2026-12-16 a local OpenMoHAA
  server running the demo data answered on Anzio with protocol 16 and
  version 0.31. The client stopped progressing during OpenGL initialization.
- [ ] Confirm joining with the original Breakthrough demo client and identify
  the Allied Assault demo separately from retail servers.
- [x] Unreal Tournament
- [x] Unreal
- [x] Tactical Ops filters the busiest 1,000 [UT entries](https://master.333networks.com/json/ut?r=1000&p=1&s=numplayers&o=d)
  for TO340, TO350 and s_SwatGame. On 2026-12-16 two public servers
  answered OpenASE queries with TO340 and TO350 respectively.
- [x] Medal of Honor: Pacific Assault and demo, [direct GameSpy queries](rust/tests/pacific_assault.rs).
  The [demo manual](https://www.moddb.com/games/medal-of-honor-pacific-assault/downloads/medal-of-honor-pacific-assault-mp-demo-1)
  lists UDP 13203 and 13300. The [GameSpy identifiers](https://aluigi.altervista.org/papers/gslist.cfg)
  are mohpa and mohpad. The demo check requires gamever d1.00.
- [ ] Verify both Pacific Assault editions with live servers, including LAN-only
  hosts. Check the original clients for these two editions and Tactical Ops.
- [x] Deus Ex, Rune, Wheel of Time, Mobile Forces
- [x] Nerf ArenaBlast through [333networks](https://master.333networks.com/json/nerfarena)
  or by address. The directory returned zero entries on 2026-12-14.
- [ ] Confirm a live Nerf ArenaBlast server and client.
- [x] Serious Sam, Serious Sam: The Second Encounter (and demo)
- [x] No One Lives Forever, No One Lives Forever 2 (and demo)
- [x] Aliens vs. Predator 2 (AVPUNKNOWN server list and GameSpy queries)
- [x] KISS: Psycho Circus by address. [LANCommander](https://lancommander.app/GameServers/KissPsychoCircus/)
  documents game port 42972 and GameSpy port 42973. OpenASE checks the
  adjacent port before accepting a game address.
- [x] Aliens vs. Predator 2 demo (direct GameSpy query, separate edition)
- [x] Shogo server previews from [ShogoServers](https://www.shogoservers.com/)
- [ ] Confirm direct queries and joining on live Shogo and Blood 2 servers.
  The [Blood 2 list](https://master.333networks.com/s/blood2) was empty on 2026-12-12.
- [x] Heretic 2, Gore, Drakan, Turok 2
- [x] Daikatana and SiN (Maraakate's GameSpy master)
- [x] Global Operations
- [x] Giants: Citizen Kabuto 1.5 (community directory and DirectPlay 8)
  - Public checks on 2026-12-14 with the OpenASE scan example. Elite Force II
    returned 6 direct replies from 6 entries, Daikatana 14 from 14 and
    Descent 3 15 from 23. Giants listed one server without a measured ping.
- [ ] Verify classic Battlezone II with a live server. The
  [333networks list](https://master.333networks.com/s/bz2) was empty on 2026-12-12.
- [x] Codename Eagle. Both [CEServers](https://ceservers.net/) entries answered
  on 2026-12-13. The [hosting guide](https://codenameeagle.net/hosting/)
  distinguishes the fixed query port 4711 from the game port, normally 24711.
- [x] Codename: Outbreak by GameSpy query address. Join requires a valid
  hostport in the reply. [Direct connection reports](https://www.gog.com/forum/venom_codename_outbreak/online_multiplayer)
  differ between installations.
- [ ] Find public servers and confirm in-game connections for Outbreak and KISS.
  Both protocols have been tested with local simulated replies.
- [x] Vietcong
- [x] Operation Flashpoint: Resistance (community list and GameSpy queries)
- [x] Original Operation Flashpoint by address and LAN. Use the
  [classic game port](https://community.bistudio.com/wiki/Operation_Flashpoint%3A_FAQ%3A_MultiPlayer)
  (2234 by default) and query the next port for an opflash reply.
- [ ] Verify a live classic server and client. Keep the Resistance directory separate.
- [x] ST: Bridge Commander
- [x] Command & Conquer: Renegade (Tiberian Technologies GameSpy master)
- [x] Renegade demo and Terminus (GameSpy query address, advertised game port required for Join)
- [x] Laser Arena (direct GameSpy query, join using hostport)
- [x] IL-2 Sturmovik: Forgotten Battles / 1946. On 2026-12-13, 12 of 15
  [listed servers](https://joingameservers.com/il2-sturmovik-server) answered
  with `il2sturmovikfb`. Check the version and mods on each server.
- [x] Original IL-2 Sturmovik (direct GameSpy and LAN, separate from Forgotten Battles)
- [x] Red Ace Squadron (GameSpy query address and LAN)
- [x] Baldur's Gate, Baldur's Gate 2, Baldur's Gate 2: Throne of Bhaal (GameSpy query address and LAN)
- [x] Deer Hunter 3, 4 and 5, Trophy Hunter 3, Wild Wings (GameSpy query address and LAN)
- [x] Rally Masters, RalliSport Challenge (GameSpy query address and LAN)
- [ ] Confirm live servers and client connections for the four groups above.
  The [333networks API](https://333networks.com/json) returned no entries
  for dh3, dh4, dh5 or ras on 2026-12-14. The rally response contained
  unrelated games, so it is not used as a Rally Masters directory.
- [x] Counter-Strike, Team Fortress Classic, Day of Defeat (Steam)
- [x] Half-Life, Condition Zero, Opposing Force, Deathmatch Classic, Ricochet (Steam)
- [x] [WON2](https://v5.steamlessproject.nl/index.php?page=jumpstart_players) for retail
  Half-Life, Counter-Strike, Day of Defeat and Gunman Chronicles. On 2026-12-14
  OpenASE listed 18, 62, 1 and 0 addresses respectively. Direct status replies
  came back from 1 of 3, 2 of 3 and 1 of 1 sampled servers for the first three games.
- [ ] Confirm retail client joins and find a live Gunman Chronicles server.
- [x] Counter-Strike: Source, Day of Defeat: Source, Half-Life 2: Deathmatch
- [x] Half-Life 2 multiplayer mods on Steam app 320 by address and LAN.
  [Local UDP tests](rust/tests/source_moh.rs) exclude stock folders and other applications.
- [ ] Test live Source mod clients and find a filtered public directory.

### Descent 3 native direct IP

- [x] Descent 3 (the official client's direct-IP list, native UDP status and LAN discovery)

### Quake 1 and 2 family (small variants of the Quake protocol)

- [x] QuakeWorld
- [x] Quake 2, including Telefragged and the [Q2Servers list](https://q2servers.com/?raw=1)
- [x] Historical QFusion by address and LAN. Support the
  [early status format](https://github.com/Warfork/qfusion_old/blob/a4a2ba47/server/sv_main.c)
  and [later getinfo replies](https://github.com/Warfork/qfusion_old/blob/d2fa7fcf/server/sv_main.c).
  On 2026-12-14 dpmaster.deathmask.net returned empty lists for both
  [named QFusion requests](https://github.com/Warfork/qfusion_old/blob/d2fa7fcf/client/cl_main.c)
  (protocols 42 and 43).
- [ ] Confirm a historical QFusion connection with a live server and client.
- [x] Kingpin
- [x] Soldier of Fortune (GameSpy v1: 333networks, errorist.eu, OpenSpy)

### Doom 3 engine

- [x] DOOM 3, Quake 4

### Unreal Engine 2

- [x] Unreal II XMP and demo by address and LAN. The server answers on
  [game port + 1](https://wiki.unrealadmin.org/Setting_Up_A_Server_%28XMP%29).
  Match XMPGameDemo separately and decode the extra player properties.
- [x] On December 20, 2026 the [XMP Community directory](https://xmpcommunity.com/ms/)
  returned four full-game servers. All answered UDP queries. OpenASE
  resolved query ports 7738, 7778 and 8889 to game ports 7737, 7777 and
  8888, keeping two servers on the same host distinct.
- [ ] Confirm joining with the full XMP client.
- [x] Unreal Tournament 2003 (and demo)
- [x] Unreal Tournament 2004 and demo. The legacy GameSpy view uses the
  [UT2004 directory](https://ut2004master.333networks.com/json/ut2004).
  Four public servers answered on game port + 10 on 2026-12-16, including
  builds 3339, 3369 and 3374. Directory previews alone do not confirm
  GameSpy support. See [port and identity tests](rust/tests/ut2004_old.rs).

### The ASE protocol itself

These games answered ASE's own query, so OpenASE can speak it too.

- [x] Multi Theft Auto (San Andreas)
- [x] [Classic Multi Theft Auto](rust/tests/mta_classic.rs) by address and LAN.
  The MTA 0.5 Vice City test uses a reply captured from a dedicated server.
  Four public San Andreas servers also answered on 2026-12-16.
- [ ] Verify joining with MTAClient.exe.
- [x] GTA3:MTA (direct and LAN queries, separate from San Andreas)
- [x] Battlefield 1942 (GameSpy v1 via OpenSpy), Battlefield Vietnam (GameSpy v2)
- [x] Battlefield 1942 multiplayer demo and Secret Weapons demo (direct
  and LAN queries). [Loopback tests](rust/tests/bf_demos.rs) check the
  edition, map and extension. Select the Secret Weapons executable manually
  if its registry entry is missing. Both editions use BF1942.exe.
- [x] Battlefield Vietnam ASE SDK test ([EYE1 loopback](rust/tests/bf_demos.rs)
  on game port + 123). The regular edition still uses GameSpy v2.
- [ ] Check the SDK test with a live server and client.
- [x] Far Cry (JoinGameServers, LAN and direct queries)
- [x] Devastation (LAN beacon and direct queries)
- [ ] Find a public Devastation directory with live entries
- [x] Painkiller, Chrome, Chaser (and demo), Scorched3D (direct and LAN queries)
- [x] Soldat (public lobby)
- [ ] Verify live client connections for these games and Laser Arena
- [x] IGI2 and demo, Purge Jihad and Purge demo (LAN and direct, version checks)
- [x] Splinter Cell Chaos Theory Coop and Versus (distinct LAN and direct replies)
- [x] Splinter Cell: Pandora Tomorrow and Sacred Underworld
  ([local status tests](rust/tests/igi_purge.rs), advertised game port required)
- [ ] Check both games with live hosts and their original clients.
- [x] Xpand Rally, Cross Racing Championship 2005 and Scrapland, including demos (LAN and direct)
- [ ] Verify these clients in game. CRC 2005 accepts both editions on the same hosts.
  Xpand Rally only takes an IP address on its join command.
- [x] [Universal Combat](https://3000ad.com/uc-changelog/),
  [Battlecruiser Millennium Gold](https://3000ad.com/bcmg-changelog/) and
  [New World Order](https://www.gameswelt.de/new-world-order/news/erweiterte-taktische-moeglichkeiten-durch-das-update-71426)
  (LAN and direct queries, [loopback tests](rust/tests/extra_ase.rs))
- [ ] Verify public servers and client connections for these three games.
- [x] Soldiers: Heroes of WWII (legacy builds), Novawar and DzWords
  (direct and LAN queries, [loopback tests](rust/tests/extra_ase.rs))
- [ ] Verify live servers and client connections for these three games,
  the Battlefield 1942 demos, GTA3:MTA and both Chaos Theory modes.
- [x] SDK test by game address ([loopback tests](rust/tests/sdk.rs)).
  Query UDP at game port + 123. No broadcast or executable auto-detection.
- [ ] Verify SDK test against a live host and client.

### GameSpy v2 and v3 (OpenSpy, BF2Hub revivals)

- [x] Battlefield 2 and Battlefield Vietnam. The Battlefield 2 demo
  supports [direct status](rust/tests/bf2_demo.rs) on the query port
  (29900 by default). Enter the reported game address in the demo manually.
- [ ] Find a live demo directory for Battlefield 2. On 2026-12-16 the
  333networks lists for nolf2d and serioussamsed also returned no entries.
- [x] SWAT 4, Tribes: Vengeance (and demo), FEAR (and demo)
- [x] Halo (and Custom Edition), Star Wars: Battlefront
- [x] America's Army 2.8.5 (AAO285.gg directory and GameSpy queries by address)

### Their own protocols

- [x] Neverwinter Nights by address, using the [NWN1 server info protocol](https://github.com/SkywingvL/nwn2dev-public/blob/b3bd8afd9a9f6c5e29b62654ff72257701240d14/NWNMasterServer/NWMasterServer.cs#L1018-L1088).
  Two [Sinfar endpoints](https://wiki.sinfar.net/index.php/Getting_Started_-_Diamond_Edition)
  answered on 2026-12-13. Both reported build 8186. A reply alone does not
  establish compatibility with an unmodified Diamond 1.69 client.
- [x] Neverwinter Nights: Enhanced Edition via the [Beamdog directory](https://api.nwn.beamdog.net/v1/servers).
  On 2026-12-14 OpenASE listed 321 endpoints. Three of the first four
  answered direct UDP queries. Joining with the game client remains unverified.
- [ ] Find an active public directory for classic NWN 1.69.
- [x] Tribes, Tribes 2
- [x] Savage and [Savage demo](rust/tests/savage_demo.rs). The demo uses a
  case-insensitive server name filter, so a matching name alone cannot
  prove compatibility. Join passes only the address to the demo.
- [ ] Verify the Savage demo with a live client and server.
- [ ] Razor Unit (and demo)
- [ ] Rogue Spear, Urban Ops, Black Thorn (no live server and an undocumented protocol)
- [x] Raven Shield
- [x] Ghost Recon (and demo), Sum of All Fears (and demo): queries only, no master left
- [x] Freelancer DirectPlay and [daily directory](https://flserver.de/topservers.php?timeframe=day).
  On 2026-12-16 OpenASE listed 41 distinct addresses. All four sampled
  servers replied, including Discovery and Rebirth. The ranking is historical.
- [ ] Confirm the [Freelancer server shortcut](https://zoneruniverse.com/about)
  with the game installed. The player must still select the LAN entry.

### DirectPlay lobby games (LAN and direct IP)

- [x] Query the first matching [DirectPlay 4 session](https://learn.microsoft.com/en-us/openspecs/windows_protocols/mc-dpl4cs/24b0e20f-57b1-4566-bc29-fa563d6c209b)
  by address for Age of Empires II, The Conquerors, Cossacks, Praetorians
  and its demo. UDP 47624 requires a TCP callback from the same host.
- [x] Query Age of Wonders: Shadow Magic on the actual [DirectPlay 8 session port](https://learn.microsoft.com/en-us/openspecs/windows_protocols/mc-dplhp/9c75bebe-911a-4819-9ed2-9380a72c5d7c).
  UDP 2302 is the initial suggestion. The host can use a different port.
- [ ] Verify these six editions with real hosts and clients. Tests on
  2026-12-17 used simulated sessions on loopback. Joining is manual.
- [ ] LAN discovery and automatic joining for DirectPlay games.
- [ ] Hidden & Dangerous, Moto GP 2, Real War, Real War: Rogue States
  and Rise of Nations.

### Direct launch and directory checks, 2026-12-17

- [x] Start Rise of Nations with its working directory and user options.
  The [original manual](https://steamcdn-a.akamaihd.net/steam/apps/287450/manuals/Manual.PDF#page=16)
  describes LAN selection and Join IP. Both are handled inside the game.
  The [process test](rust/tests/manual_join.rs) checks the arguments and
  working directory for this launcher and the ten direct clients with a
  stand-in executable. Run `cargo test --test manual_join` from `rust/`.
- [ ] Verify a real Rise of Nations session. No compatible installation
  was available for this test.
- [ ] Find active listings. The 333networks API returned zero entries for
  [Rogue Spear](https://master.333networks.com/json/roguespear),
  [Urban Ops](https://master.333networks.com/json/rsurbanops) and the
  [Allied Assault demo](https://master.333networks.com/json/mohaad).
  Empty lists do not establish client compatibility.
- [ ] Repeat the original Allied Assault client and demo tests. Both executables
  started on Windows against protected loopback servers. Neither server logged
  a join in this run. The available client logs predated the tests.

- [x] OpenASE launched the Windows demos of UT2003 and UT2004 against
  password-protected loopback servers. Both clients loaded their maps
  (DM-Antalus and DM-Rankin) and both servers recorded the new players.
  Neither admitted the wrong password. UT2004 reported WRONGPW explicitly.
- [ ] Verify the original Breakthrough client in game. OpenASE resolved
  query port 12323 to game port 12223, then Windows required elevation
  to launch the installed War Chest executable (error 740).
- [x] [Direct launch arguments](rust/tests/manual_join.rs) checked with a Windows
  argument recorder for Hidden & Dangerous, Medal of Honor demo, Moto GP 2,
  Razor Unit and its demo, Real War and Rogue States, Rogue Spear, Urban Ops
  and Black Thorn. These ten entries remain outside the query count.
- [ ] Confirm in-game connections for these clients and identify their query
  protocols. Rise of Nations still requires manual LAN selection.
- [x] Public lists returned 87 addresses for Aliens vs. Predator 2, 21 for
  Operation Flashpoint: Resistance and two for Codename Eagle. Direct replies
  from the first two addresses in each list numbered 2, 1 and 2 respectively.
  Shogo listed 19, America's Army five and Giants one. No entries were returned
  for QFusion, Blood 2 or Battlezone II.

### Additional games, 2026-12-17

OpenASE received live status replies for [ten more titles](CATALOG.md).
Directory checks returned 310 entries for Xonotic, 20 for Nexuiz, 23 for
Warsow, nine for Smokin' Guns, three for POSTAL 2 and two for Undying.
These counts include servers that may time out. Tremulous, Unvanquished,
Nightfire and Rocky Mountain Trophy Hunter 2003 replied by address.
Client joins remain unverified for all ten games.

The local snapshot reader loaded 55,871 rows with 22,374 reported players.
For the 63 remaining catalog-only entries, verify the edition, transport and response
format before enabling live queries. Keep ambiguous directory tags separate.

### Live checks, 2026-12-17

- Both Alien Arena masters replied. OpenASE merged 20 addresses and received
  17 status replies in one pass. A second pass returned 16 replies.
  OpenASE launched the [Windows client](https://github.com/alienarena/alienarena/tree/b73f7769e4b65407f0dd231d9922f810fa2451d1)
  with the reported address. The client logged a successful connection and
  a fresh query confirmed the test player on dm-dynamo. The local Windows
  dedicated server exited during startup on two maps. Only the public join
  was verified. The client also reported a missing lightmap on dm-dynamo.
- Direct queries returned Sidi_Power_Plant_coop (Battlefield 2142),
  DE_VALLEY (Contract Jack), Central Texas (Deer Hunter 2004), Labs
  (Perseus Mandate), VCTF-AnarchyHalls_Coda (UT3) and park (Vietcong 2).
  Client joins for these six games remain unverified.
- For [#1](https://github.com/samhan-io/OpenASE/issues/1), the Windows
  multiplayer demos of UT2003 (2206) and UT2004 (3334) joined local servers
  through the current launch code. Both server logs recorded the player.
  Client logs confirmed DM-Antalus and DM-Rankin respectively. Full editions
  still need separate checks.
- For [#4](https://github.com/samhan-io/OpenASE/issues/4), both Codename Eagle
  servers responded. Operation Flashpoint: Resistance listed 22 endpoints
  and one of the first two responded. Shogo listed 19, America's Army five and Giants
  one. QFusion, Blood 2 and Battlezone II returned empty lists.

### Multiplayer series, 2026-12-17

- [x] OpenASE received 19 Red Faction addresses from the FactionFiles tracker.
  All 19 answered a status query during the check. The launcher argument test
  covers custom ports. In-game travel remains unverified.
- [x] OpenASE displayed 15 CryMP entries, 23 Crysis Wars entries and six
  Soapbox Race World servers. These service previews have no UDP ping.
- [x] Add an in-game multiplayer folder with 56 client launches, including
  Hot Pursuit 2 from the earlier directory sample. See [edition details
  and sources](MULTIPLAYER.md). A Windows argument recorder ran from a
  path with spaces for all 56 entries. It confirmed the working directory
  and quoted arguments without opening Steam or a game client.
- [ ] Verify the new client launches with installed games and record which
  legacy network providers and community patches each edition requires.

## Not done yet

- [ ] Steam server list checked with a real API key (code is unit-tested only)
- [ ] Join commands of many newer games tested with the games installed ([issue #1](https://github.com/samhan-io/OpenASE/issues/1))
  - [x] Keep extra flags after the server URL as required by
    [SWAT 4](https://induktio.net/wiki/Command_line_parameters).
    On 2026-12-14 three sampled servers answered direct queries.
  - [x] A Windows argument recorder checked SWAT 4, Nerf ArenaBlast and
    the four WON2 games on 2026-12-14. In-game connections remain unverified.
  - [x] Quake II on Windows with Yamagi Quake II 8.70a and the official demo data.
    OpenASE launched the client and joined a password-protected local server.
  - [x] Allied Assault, Spearhead and Breakthrough on Windows with OpenMoHAA
    v0.82.1 and the multiplayer demos. OpenASE used each server's advertised
    game port for open and password-protected sessions.
  - [x] QuakeWorld on Windows with [ezQuake 3.6.6 and MVDSV](https://github.com/nQuake/distfiles/tree/befcaca47d665045271d7d27886d3f8e66eb5411).
    OpenASE launched the client with extra arguments and joined open and
    password-protected local sessions. [Vanilla QuakeWorld confirmed by TPort777](https://github.com/samhan-io/OpenASE/issues/6#issuecomment-7656940058).
  - [x] [Unreal II XMP multiplayer demo](https://www.frag-net.com/game_unreal2.html)
    build 1001 on Windows, 2026-12-14. OpenASE queried UDP 49778 and launched
    U2XMP.exe on 127.0.0.1:49777. The XMP-Garden server logged a successful
    join and OpenASE displayed the player. See [captured replies](rust/tests/xmp.rs).
  - [x] On 2026-12-16 OpenASE launched U2XMP.exe with a password
    on a local XMP-Garden server. A new query to UDP 49778 showed the
    requested player name after connecting to game port 49777. A repeat
    test confirmed the player after allowing extra time for the map to load.
  - [x] On 2026-12-17 the XMP demo joined the protected local server again.
    The player list changed from zero to one and included the requested name.
  - [ ] Retest the original Spearhead client. On 2026-12-17 OpenASE resolved
    local query port 12313 to game port 12213. Windows required elevation
    to start moh_spearhead.exe (error 740).
  - [x] A Windows argument recorder checked full XMP, historical QFusion
    and classic Operation Flashpoint on 2026-12-14.
  - [x] Windows multiplayer demos of UT2003 (2206, DM-Antalus) and UT2004
    (3334, DM-Rankin). Both clients joined local servers with and without
    a password and with extra launch switches. On 2026-12-16 both
    password-protected retests showed the player in the server log and
    in the OpenASE player list.
  - [x] Check the arguments received by a Windows test executable for 11 launches
    on 2026-12-13. This covers the two Serious Sam games, Halo and Halo CE,
    NOLF and NOLF2, MTA, Codename Eagle, IL-2 and Neverwinter Nights.
    See [argument tests](rust/tests/join_commands.rs) and [protocol tests](rust/tests/protocols.rs).
  - [x] On 2026-12-14 a Windows argument recorder received the expected game
    addresses for Enhanced Edition, KISS and Outbreak. Multi-word player names
    and passwords stayed intact where supported.
  - [x] Original Allied Assault 1.2.1.280 on Windows, 2026-12-14. OpenASE
    queried 12389 and launched MOHAA.exe on 12289. The protected OpenMoHAA
    server logged CS_ACTIVE on mohdm6 and rejected a wrong password.
    The isolated test copy needed the installed sound drivers and Mss32.dll
    for the client to stay open after joining.
  - [x] Original Spearhead and Breakthrough clients on Windows, 2026-12-14.
    OpenASE queried 12579 and 12591, then launched the clients on 12479 and
    12491 respectively. Client and server logs confirmed entry on mohdm6
    with password-protected OpenMoHAA servers configured for each expansion.
  - [x] On 2026-12-17 the XMP demo rejoined the protected XMP-Garden
    server. OpenASE found the requested player on query port 49778.
  - [ ] Retest the original Allied Assault multiplayer demo. On 2026-12-14
    MOHAANetDemo.exe stopped during graphics initialization. On 2026-12-15
    OpenASE queried a local OpenMoHAA demo server on 12557 and launched
    OpenMoHAA on 12457. The client stopped progressing during OpenGL setup.
    The server reported mohaa, which does not distinguish it from retail.
    On 2026-12-16 another attempt with the original demo failed during
    startup (Windows Application event 1000). The server recorded no join.
    On 2026-12-17 OpenASE launched MOHAANetDemo.exe against the original
    demo server. The client log ended during OpenGL initialization, Windows
    recorded event 1000 and the player count remained zero.
  - [ ] The [AvP2 demo](https://archive.thedatadungeon.com/aliens_versus_predator_2_2001/distributions/2001-10-08_microsoft_windows_v1.0.9.2_mp_demo/)
    launched through LithTech. No UDP packet reached the loopback listener
    within 25 seconds on repeated attempts. Confirm a connection in game.
  - [ ] Verify actual connections using installed clients. Command references
    include [Serious Sam](https://github.com/Croteam-official/Serious-Engine/blob/b408e88a16fd01aa1cfd0e0a999c86c2c1437c9e/Sources/SeriousSam/CmdLine.cpp#L112-L133),
    [Halo](https://www.reclaimers.net/h1/engine/arguments/),
    [NOLF](https://github.com/nolffan/nolfsrc/blob/d3b376031b34c6fea50fac3efaa779805da17709/src/game/ClientShellDLL/GameClientShell.cpp#L1253-L1267),
    [NOLF2](https://github.com/jsj2008/lithtech/blob/0eab18289bed72879eddb648d3311075b108cf46/NOLF2/ClientShellDLL/ClientShellShared/InterfaceMgr.cpp#L1322-L1362),
    [Codename Eagle](https://codenameeagle.net/command-line/),
    [IL-2](https://www.avsim.su/wiki/il-2-shturmovik-faq/) and
    [Neverwinter Nights](https://wiki.nwnarelith.com/Connecting).
  - [ ] Repeat the join tests with retail UT2003 and UT2004.
  - [ ] Test these documented launch arguments with installed clients:
    [Giants](https://giantswd.org/index.php?file=60),
    [Resistance](https://github.com/Poweruser/OFPMonitor/blob/d68960e17134785a4e8b00932c2a30527e9d2066/Unit2.cpp#L110-L125),
    [F.E.A.R.](https://github.com/jsj2008/lithtech/blob/0eab18289bed72879eddb648d3311075b108cf46/FEAR/ClientShellDLL/InterfaceMgr.cpp#L1495-L1506)
    and [Multi Theft Auto](https://github.com/multitheftauto/mtasa-blue/blob/c68c079a951994ef12bd9a5cbed20f010805a15a/Client/core/CCore.cpp#L1729-L1878).

### December 20, 2026 checks

- [x] Recheck [Join](https://github.com/samhan-io/OpenASE/issues/1) using the
  Windows demos on loopback. UT2003 (DM-Antalus) and UT2004 (DM-Rankin)
  admitted the test player on open and password-protected servers. Both
  rejected an incorrect password. The Unreal II XMP demo loaded XMP-Garden
  on a protected server and a subsequent query returned the test player's name.
  Retail builds still need separate checks.
- [x] Recheck 16 directories for the [community master request](https://github.com/samhan-io/OpenASE/issues/4).
  Thirteen returned entries, including 87 for Aliens vs. Predator 2, 23 for
  Operation Flashpoint: Resistance and 19 for Shogo. QFusion, Blood 2 and
  Battlezone II returned none. A separate Blood 2 address and two Shogo
  game ports timed out. Directory counts do not measure accessibility.
- [ ] Confirm live replies from Dirt Track Racing II, F1 1999-2000 Compilation
  and Line of Sight: Vietnam after [local GameSpy tests](rust/tests/next_games.rs).

- [x] Three Legends of Might and Magic servers answered UDP status queries.
  Each advertised the game on port 29800 and status on port 29801.
- [ ] Verify live status for Republic Commando, Terminator 3 and THUG Pro.
  Keep Deer Hunter 2005 separate until its replies can be distinguished
  reliably from Deer Hunter 2004.
- [ ] Find an active original Neverwinter Nights directory. The direct
  [Victorian Nordock](https://victoriannordock.com/) check on UDP 5121
  did not return server information. No new master was confirmed for
  QFusion, Blood 2 or classic Battlezone II.

### Client and directory checks, 2026-12-20

- [x] The UT2003 and UT2004 Windows demos joined open and protected
  local servers on DM-Antalus and DM-Rankin. Neither admitted the
  incorrect password. UT2003 needed a longer wait to confirm the
  protected map load in the client log.
- [x] Alien Arena connected to a public server. A new status request
  showed the test player on dm-dynamo. The client reported a missing
  lightmap. The protected Unreal II XMP demo server on XMP-Garden
  also reported the test player.
- [x] Directory results included 19 Shogo, 5 America's Army, 87 Aliens
  vs. Predator 2 and 23 Operation Flashpoint Resistance entries.
  These are listings, not successful joins. QFusion, Battlezone II and
  Blood 2 returned no listings in this pass.
- [x] Rechecked 16 directories for issue #4. Thirteen returned entries.
  These included Elite Force II (6), Daikatana (14), SiN (3), Descent 3
  (29), Renegade (35), Codename Eagle (2), Giants (1), IL-2 Forgotten
  Battles / 1946 (15) and Neverwinter Nights Enhanced Edition (323).
  The original Neverwinter Nights directory is still unverified.
- [ ] Retry Quake III Arena with a working local dedicated server. The
  Windows executable exited with code 2 before binding its UDP port.
- [ ] Test live sessions with [six additional clients](CATALOG.md#six-clients-requiring-a-configured-executable).
- [ ] Verify sessions with the [nine new PC clients](CATALOG.md#pc-editions-checked-on-december-20-2026).

### Additional checks on December 20, 2026

- [x] Urban Terror 4.3 joined a local dedicated game on ut4_casa through
  OpenASE. The server logged ClientBegin and a fresh status query listed
  the test player. The UT2003 and UT2004 demos passed open and protected
  joins again and rejected incorrect passwords. Unreal II XMP reported
  the player on the protected XMP-Garden server.
- [x] Alien Arena stayed listed on a public dm-turbo server after installing
  the matching [map and terrain files](https://github.com/alienarena/alienarena/tree/b73f7769e4b65407f0dd231d9922f810fa2451d1/data1/maps)
  in the test client. The server lacked an optional lightmap. A separate
  dm-warmachine attempt failed because the client lacked that map. The
  Windows dedicated server exited during local startup.
- [x] All four [Tesseract](CATALOG.md#tesseract) servers returned status.
  Thirteen of the 16 directories checked for issue #4 returned entries.
  QFusion, Blood 2 and classic Battlezone II still returned none. The
  324 Enhanced Edition entries do not establish classic NWN support.
  Victorian Nordock did not answer the original NWN query on UDP 5121.
- [ ] Verify manual joins for Tesseract and the seven new PC launch profiles.

### Directory and client retests, December 20, 2026

- [x] With Unreal II XMP included, 14 of 17 directory checks returned
  entries. QFusion, Blood 2 and classic Battlezone II still returned none.
  The Enhanced Edition directory does not cover original Neverwinter Nights.
- [x] Urban Terror 4.3 joined a protected local game on ut4_casa. The
  server logged ClientBegin and OpenASE listed the test player. The XMP
  demo also joined the protected XMP-Garden server on port 30777.
- [ ] Verify sessions with the Act of War: High Treason demo, Age of
  Empires II Trial, Line of Sight: Vietnam demo and Saturday Night Speedway.
  Only the configured launch paths have been tested.

### Directory and client retests, December 21, 2026

- [x] Joined password-protected local sessions with Urban Terror 4.3,
  Unreal II XMP demo and OpenMOHAA for Allied Assault, Spearhead and
  Breakthrough. The servers recorded the players entering the sessions.
- [x] 14 of 17 directory checks returned addresses, including four for
  Unreal II XMP. Battlezone II, Blood 2 and QFusion returned empty lists.
- [x] Verified 162 configured client launches with a test executable.
  Decoded embedded artwork for 340 entries offline.
- [ ] Test Lionheart, Scrabble v2.0 and F.E.A.R. 2 (PC, Japan) with installed
  clients. Check what remains playable in Dawn of Magic 2 after shutdown.

### Catalog and client follow-up, December 21, 2026

- [x] Repeated five password-protected local joins. Urban Terror 4.3
  registered the player on ut4_casa. OpenMOHAA reported active players on
  mohdm6 (Allied Assault), MP_Malta_DM (Spearhead) and mp_palermo_obj
  (Breakthrough). The Unreal II XMP demo loaded XMP-Garden and its server
  returned the player's name.
- [x] 14 of 17 directory checks returned listings. Classic Battlezone II,
  Blood 2 and QFusion were still empty. KISS: Psycho Circus and the original
  Neverwinter Nights still require a manual address.
- [x] Cover every catalog entry with embedded artwork. Replace the remaining
  [19 thematic icons](rust/assets/game-icons/README.md#thematic-icons) as
  verified game artwork becomes available.
- [ ] Verify a multiplayer league with an installed copy of Baseball Mogul 2010.

### 0.9.16 checks, December 21, 2026

- [x] Repeated password-protected local joins with Urban Terror 4.3,
  Unreal II XMP demo and the three OpenMOHAA demo profiles. Server logs
  confirmed entry for Urban Terror and all three Medal of Honor editions.
  XMP reported the client in the player list on XMP-Garden.
- [x] 14 of 17 directory checks returned addresses, including four Unreal II
  XMP servers. Classic Battlezone II, Blood 2 and QFusion returned none.
- [x] Reviewed 48 catalog-only entries. Show notes for 36 console editions,
  four PC demos, six Steam listings and two titles with local play in
  some editions. These notes do not enable server queries.
- [ ] Verify manual launch with the original 2006 Marvel: Ultimate Alliance
  client. The GameSpy shutdown limits online testing.

### Client and directory checks, December 26, 2026

- [x] Add [178 Windows profiles across six publisher groups](PUBLISHERS.md)
  with embedded artwork and a separate local multiplayer hint.
- [ ] Confirm working multiplayer options for the [nine remaining candidates](PUBLISHERS.md#service-availability-to-review).
- [x] The Windows UT2003 and UT2004 demo servers each logged a new player.
  UT2003 loaded DM-Antalus. The UT2004 client log ended before it could
  confirm that DM-Rankin had finished loading.
  The Unreal II XMP demo joined a protected XMP-Garden session on game port
  30777. A query on 30778 returned the new player after 52 seconds.
  A second check with the same name correctly refused to launch another client.
- [x] Repeat the Windows retail Medal of Honor tests through map load.
  Allied Assault and Spearhead reached `CS_PRIMED` and disconnected.
  Spearhead started without the earlier elevation error and its player briefly
  appeared in the list. Breakthrough resolved the address but its server
  recorded no connection.
  A later run with the original sound drivers, graphics extensions enabled
  and a longer startup allowance succeeded for all three clients. Each
  OpenMoHAA server logged `CS_ACTIVE` on mohdm6 and each client logged entry.
  The game port was 25332. OpenASE resolved query port 25429 and reported
  the player after 2 seconds for Allied Assault, 17 for Spearhead and 66
  for Breakthrough. Password enforcement was not checked in this run.
- [x] Recheck the 18 games in [issue #4](https://github.com/samhan-io/OpenASE/issues/4).
  Eleven directories returned entries. Battlezone II, Blood 2 and QFusion
  returned empty lists. KISS, original Neverwinter Nights, original IL-2
  Sturmovik and original Operation Flashpoint require a manual address.
  Three additional directories returned entries for Enhanced Edition,
  Forgotten Battles / 1946 and Resistance, bringing the wider sample to 14 of 17.
- [x] Connect the four remaining profiles to their original 333networks
  directories for [KISS](https://master.333networks.com/s/kiss),
  [NWN](https://master.333networks.com/s/nwn),
  [IL-2](https://master.333networks.com/s/il2sturmovik) and
  [Operation Flashpoint](https://master.333networks.com/s/opflash).
  All four returned zero entries. Keep manual addresses available.
- [ ] Confirm live entries for all seven empty directories in issue #4.

### Windows client and directory retest, December 26, 2026

- [x] Run Allied Assault, Spearhead and Breakthrough against local OpenMoHAA
  sessions on mohdm6. Each reached `CS_ACTIVE`. OpenASE listed the players
  after 4.3, 19.1 and 15 seconds respectively. The first Allied Assault
  attempt exceeded two minutes. A delayed connection reached the wrong
  edition during the first Breakthrough test. Both passed on separate retries.
- [x] Repeat Join with the UT2003 and UT2004 demos. Both local UCC servers
  logged the new player and OpenASE listed them on DM-Antalus and DM-Rankin.
  The UT2004 client confirmed map load. The UT2003 client log ended during
  precaching. These results do not cover retail editions.
- [ ] The seven remaining directories in [#4](https://github.com/samhan-io/OpenASE/issues/4)
  returned no entries. Separate checks returned 22 entries for Operation
  Flashpoint: Resistance, 338 for Neverwinter Nights: Enhanced Edition and
  15 for IL-2 Forgotten Battles / 1946 after retrying a timeout. These are
  different editions.

Set `OPENASE_TEST_WAIT_SECS` to a positive number of seconds for clients
that start slowly. The default observation window is 120 seconds.

To repeat a local test, start a loopback server that reports player names.
From `rust/`, run `cargo run --locked --example verify_join -- <game-id> <game-port> <exe> <unique-name> [extra-args]`.
Use `OPENASE_TEST_QUERY_PORT` for a custom query socket and a disposable
`OPENASE_TEST_PASSWORD` for protected sessions. Check the
server log if the game hides player names, then close the test client and server.
For a directory-only check, run `cargo run --locked --example scan -- <game-id> 0`.

### Client and directory checks, December 27, 2026

- [x] Confirm Allied Assault reached `CS_ACTIVE` on mohdm6 and both
  UT2003 and UT2004 demo servers logged a new player after Join.
  The retail editions in [#1](https://github.com/samhan-io/OpenASE/issues/1)
  still need separate tests.

- [x] Add LAN probes for classic Battlezone II and Blood 2. Loopback tests
  cover the GameSpy tags and Blood 2's separate status port. A live LAN
  server for each game is still needed for end-to-end verification.
- [x] Add [Maraakate's Blood 2 directory](https://maraakate.org/gamespy/blood2.txt)
  alongside 333networks. The live text file was empty. Local tests cover
  duplicate entries, an empty reply and an HTML landing page.
- [ ] Find live listings for the seven remaining games in [#4](https://github.com/samhan-io/OpenASE/issues/4).
  All nine requests returned zero entries, including QFusion protocols
  42 and 43 and both Blood 2 sources. Separate checks found 20 listings
  for Operation Flashpoint: Resistance, 15 for IL-2 Forgotten Battles / 1946
  and 320 for Neverwinter Nights: Enhanced Edition.

Run this from `rust/` to check each built-in directory independently.
The command reports request failures separately from empty results.

```sh
cargo run --locked --example scan -- directories ase-battlezone-ii ase-blood-2 ase-qfusion ase-il-2-sturmovik ase-kiss-psycho-circus ase-neverwinter-nights ase-operation-flashpoint
```

### Windows Join and LAN discovery, December 27, 2026

- [x] Reproduce a pending Breakthrough setup followed by a connection to
  the previous test port. Check for both expansion clients and their setup
  programs before launching either retail executable on Windows. The game
  may exit successfully while setup still holds the original Join request.
- [x] Retest the original Windows clients with separate local OpenMoHAA
  servers on mohdm6. Breakthrough joined port 28132 and Spearhead joined
  port 28332. Both logs showed the expected player reaching `CS_ACTIVE`.
  A second Join was blocked during each game. Close each client normally
  and check fresh logs when repeating the test.
- [x] Add LAN discovery for [Neverwinter Nights 1.69](https://www.nwnlexicon.com/User:Squatting_Monk#Hosting_Your_First_Game)
  on UDP 5121. Loopback tests check the [NWN packets](https://github.com/niv/neverwinter.nim/blob/4fa6274e0bb472abbf104ac6d5b331cc6ebe7cb1/private/packets.nim)
  and require build 8109. Send QFusion's legacy status request on both
  27910 and 27911. Live LAN validation is still pending for both games.
- [ ] All nine requests for the seven remaining games in [#4](https://github.com/samhan-io/OpenASE/issues/4)
  returned empty lists again. The separate directories for Resistance,
  Forgotten Battles / 1946 and NWN Enhanced Edition listed 22, 15 and
  319 servers respectively.

### Join verification and edition checks, December 27, 2026

- [x] Run the original Windows clients against separate local OpenMoHAA
  servers on mohdm6. Allied Assault (29532), Spearhead (29332) and
  Breakthrough (29132) each appeared in the player list and reached
  `CS_ACTIVE` under the expected player name. Set `OPENASE_TEST_MOH_LOG`
  to the running server's `qconsole.log` before using `verify_join` to
  require both checks. Only complete lines added after starting the test
  count. Allied Assault needed confirmation in its recovery window.
- [x] Check GameSpy LAN replies for IL-2, Forgotten Battles, KISS and
  Operation Flashpoint with simulated packets. Prefer the same game tag
  as direct queries and avoid treating unrelated games as UT99 on shared
  ports. Keep the KISS query port and use the Flashpoint game port.
- [x] Reject known edition mismatches in Neverwinter Nights status replies.
  The [Beamdog feed](https://api.nwn.beamdog.net/v1/servers) listed 322
  sessions on build 8193 and two on 8186. Neither build counts as classic.
  Missing build information still permits a status response.
- [ ] All nine built-in requests across the seven remaining games in
  [#4](https://github.com/samhan-io/OpenASE/issues/4) returned zero listings.
  The separate Resistance and Forgotten Battles / 1946 lists returned
  22 and 15 entries respectively.

### 0.9.20 checks, December 27, 2026

- [x] Run Allied Assault, Spearhead and Breakthrough with separate local
  OpenMoHAA servers. Each expected player was listed and reached
  `CS_ACTIVE` on mohdm6. Breakthrough required a choice in the recovery
  window after the Spearhead test process failed to exit normally.
- [x] Repeat with the tagged 0.9.20 source. All three Windows clients
  started and closed normally. Allied Assault (31532), Spearhead (31332)
  and Breakthrough (31132) reached active play. The UT2003 and UT2004
  demos joined password-protected local UCC servers. Their logs confirmed
  DM-Antalus and DM-Rankin. Retail UT clients remain unverified.
- [x] Check all 205 active profiles for unique IDs and decodable bundled
  artwork. Expand the 187 configured Join commands with a test address.
  This checks arguments only. See [#1](https://github.com/samhan-io/OpenASE/issues/1)
  for the remaining client tests.
- [ ] Eleven of the 18 games in [#4](https://github.com/samhan-io/OpenASE/issues/4)
  returned listings. All nine requests across the other seven games returned
  empty lists. Resistance (22), Forgotten Battles / 1946 (15) and Enhanced
  Edition (325) are separate editions.

### Edition follow-up after 0.9.20

- [x] Query [UT3.sk](https://ut3.sk/en/master-server) and u3.opnheat.net.
  On December 27, 2026, 12 of 16 listed endpoints answered status queries.
  Pass the reported game port to UT3.exe and show the console command
  when the game path is missing.
- [x] List [Longweep PC sessions](https://longweep.net/live) for Far Cry 2.
  The directory returned 26 sessions on December 27, 2026.
- [ ] Verify travel into a match with the installed UT3 client and confirm
  that a listed Far Cry 2 session can be found and joined in the community client.

### Directory and client retests, December 27, 2026

- [x] Reject conflicting GameSpy identities for Battlezone II and Blood 2
  on direct and LAN queries. Loopback tests also cover old direct replies
  without an identity and mixed-case game names.
- [ ] All nine requests for the seven remaining games in [#4](https://github.com/samhan-io/OpenASE/issues/4)
  returned empty lists. All 22 addresses from [OFP Is Not Dead](https://master.ofpisnotdead.com/servers.txt)
  answered with `opflashr` (Resistance). Forgotten Battles / 1946 returned
  15 entries and Neverwinter Nights: Enhanced Edition returned 335.
- [x] Repeat local joins on mohdm6 with the original Windows clients.
  Allied Assault, Spearhead and Breakthrough each reached `CS_ACTIVE`
  and confirmed entry in the client log. The UT2003 and UT2004 demo
  servers logged both players on their respective maps, DM-Antalus and
  DM-Rankin. Client logs ended before full map load could be confirmed.
  These runs used open sessions.
- [x] Detect the GOG Far Cry 2 client on Windows and copy a Longweep
  session name from the context menu. GOG detection was tested against
  Fortune's Edition. Joining a community session remains unverified.

### 0.9.21 release, December 28, 2026

- [x] Publish [OpenASE 0.9.21](https://github.com/samhan-io/OpenASE/releases/tag/v0.9.21).
  The [release workflow](https://github.com/samhan-io/OpenASE/actions/runs/52387085361)
  built and scanned all five packages. The downloaded files matched SHA256SUMS.txt.

- [x] Request [SA-MP / open.mp](https://open.mp/docs/tutorials/QueryMechanism)
  and [VC:MP](https://wiki.vc-mp.org/wiki/Query_Mechanism) players on selection.
  Four public SA-MP servers returned 19, 4, 17 and 4 names. Three VC:MP
  servers returned 9, 10 and 4. Each list matched its live player count.

- [x] Repeat Windows joins with the original Medal of Honor clients against
  separate open OpenMoHAA servers on mohdm6. Allied Assault (36132),
  Spearhead (36232) and Breakthrough (36332) were listed after 4.3, 16.9
  and 6.4 seconds. Server logs confirmed new `CS_ACTIVE` transitions and
  each client logged entry into the game.
- [x] Test missing GameSpy identifiers over loopback for LAN discovery
  and direct game queries. Preserve the primary identifier when present.
- [x] Verify [Victorian Nordock](https://victoriannordock.com/2022/02/06/victorian-nordock-enhanced-edition/)
  by address. The classic port 5121 reported build 8109 and module
  Epic-Nordock. Port 5122 reported Enhanced Edition build 8193.
- [ ] Find public listings for the seven remaining games in [#4](https://github.com/samhan-io/OpenASE/issues/4).
  All nine requests returned empty lists. A manual server address does
  not count as a directory. The other eleven games returned listings.
- [ ] Confirm a client join for the original Far Cry. One of two listed
  servers returned status on am_industry. A status reply only verifies
  that OpenASE can query the server.

## Server discovery and client checks (2026-12-29)

- [x] Support supplementary `.txt` lists in 333networks profiles. Classic
  Neverwinter Nights now checks a [maintained list](docs/servers/nwn.txt)
  alongside the API. [Victorian Nordock](https://victoriannordock.com/2022/02/06/victorian-nordock-enhanced-edition/)
  answered on 5121 with Epic-Nordock and 40 slots. This is the existing
  example address, now available on refresh.
- [ ] Find active external directories for the seven games in [#4](https://github.com/samhan-io/OpenASE/issues/4).
  All nine external requests returned empty lists for Battlezone II,
  Blood II, QFusion, IL-2 Sturmovik, KISS: Psycho Circus, classic NWN and
  original Operation Flashpoint. The other 11 games still returned listings.
- [x] Retest the original Allied Assault, Spearhead and Breakthrough clients
  on local OpenMoHAA servers (mohdm6). Both sides confirmed entry in each case.
  All three clients also joined with a correct password and rejected an
  incorrect one. Each success logged `CS_ACTIVE` and client entry. Each
  rejection logged `Invalid password` without activation.
- [x] Mark missing GameSpy password flags as unknown for the three clients.
  OpenMoHAA a72bc15 omitted the flag in both open and protected tests.
- [ ] Verify manual password entry end to end through the desktop UI.

### Community list checks (2026-12-29)

- [x] Add `scan community` to check a single proposed list without changing
  the saved profile. The [classic NWN list](docs/servers/nwn.txt) returned
  Epic-Nordock. [Maraakate](https://maraakate.org/gamespy/blood2.txt) was empty.
- [ ] Find compatible sources for the six other titles. Eight built-in
  requests returned zero entries. All 19 addresses in the
  [Resistance list](https://master.ofpisnotdead.com/servers.txt) failed
  the original Operation Flashpoint identity check. The
  [TYPHOON server](https://www.gs4u.net/en/s/409422) responded as RES 1.99.
  Twelve of 15 Forgotten Battles / 1946 servers replied to that profile.
  Neither list was added to the original edition.

### Per-game LAN discovery (2026-12-29)

- [x] Add a scoped LAN search for original Battlezone II, Blood II, IL-2
  Sturmovik, KISS: Psycho Circus, Operation Flashpoint and QFusion. Reject
  invalid QFusion challenges instead of showing a Quake III server.
- [x] Verify the six searches with simulated UDP responders on the local
  machine, including Blood II's alternate status socket and the Flashpoint
  game port. No live hosts answered the separate LAN search.
- [ ] Verify these six editions with actual game clients and public hosts.
  Eight directory requests returned empty lists. The [Qtracker listings](https://www.qtracker.com/server_lists.php)
  could not be retrieved during this check.

### QFusion and connection checks (2026-12-31)

- [x] [QFusion 3.10 for Windows](https://sourceforge.net/projects/l33t/files/qfusion/release%2010/)
  joined a local dedicated instance of the same executable on port 27911.
  Both logs confirmed entry on ravendelux with Quake III Arena data in baseq3.
  A roster entry alone was premature when the default player model was missing.
  Set `OPENASE_TEST_QF_LOG` to the server's active baseqf/qconsole.log with
  `+set logfile 2` and enable detailed replies on the isolated test server.
- [x] Support [QFusion short replies](https://github.com/Warfork/qfusion_old/blob/d2fa7fcf/server/sv_main.c#L174-L207)
  with sv_public 0. The local server returned the map and 0/8 players.
- [x] Correct Operation Flashpoint's explicit query port in verify_join and
  test the original IL-2 argument order. Use the [Battlezone II 1.3 documented
  connection flag](https://matesfamily.org/bz2/Readme13.pdf#page=18).
- [ ] Verify Battlezone II, Blood II, IL-2 Sturmovik, KISS and Operation
  Flashpoint with installed clients. The six public directory searches
  remain separate from local connection tests.

## v1.0 — Polished release

- [x] Update check against GitHub Releases
- [ ] Signed Windows installer
- [ ] Flatpak on Flathub
- [x] English and French interface
- [x] User guide on the website, custom domain (https://openase.org)

## Community

- [x] `CONTRIBUTING.md`, issue templates
- [x] "good first issue" labels
- [ ] Announce on retro FPS communities (ioquake3, OpenArena, Urban Terror, 333networks)

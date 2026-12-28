# Changelog

All notable changes to OpenASE. Downloads for every version are on the
[releases page](https://github.com/samhan-io/OpenASE/releases).

## 0.9.21 — Unreleased

- Show player names when selecting a SA-MP, open.mp or VC:MP server.
  Keep the population and ping visible when the server omits its player
  list. Click the row again to retry.
- Browse Unreal Tournament 3 servers from UT3.sk and OpnHeat. Refresh
  before joining so the client gets the game port. Without a configured
  executable, OpenASE displays the console command.
- Browse Far Cry 2 PC sessions from Longweep. Copy a session name to find
  it in the community client. Both new profiles include offline artwork,
  bringing the catalog to 207 profiles and 166 distinct images.
- Detect the GOG installations of Far Cry and Far Cry 2 on Windows.
- Use Add Server from an empty directory. Neverwinter Nights 1.69 offers
  Victorian Nordock as an optional example. It is queried only after Add.
- Use the secondary GameSpy identifier when the primary field is blank
  during LAN discovery and direct queries. Reject mismatched Battlezone II
  and Blood 2 responses without requiring a tag on legacy direct replies.

## 0.9.20 — 2026-12-27

- See when OpenASE is contacting a directory and how many server queries
  have finished. The server list explains whether the directory is empty,
  unavailable or the current filters hide all results.
- Reuse or clear the last 20 direct addresses for each game. Address history
  stores no passwords. A launch does not confirm that the server accepted it.
- Find installations in additional Steam libraries and check both Windows
  registry views. Existing program locations are preserved.
- Prevent a second Windows retail launch while Spearhead, Breakthrough or
  either setup window is open. Complete setup to continue the pending Join.
- Discover classic Battlezone II, Blood 2 and Neverwinter Nights 1.69
  (build 8109) on LAN. Probe both historical QFusion ports, improve GameSpy
  identification and reject known Neverwinter Nights edition mismatches.
- Check [Maraakate's Blood 2 list](https://maraakate.org/gamespy/blood2.txt)
  alongside 333networks. Both lists were empty during testing.

The [catalog](https://github.com/samhan-io/OpenASE/blob/v0.9.20/EDITIONS.md)
contains 205 profiles in 117 series with bundled artwork.
See the [test history](https://github.com/samhan-io/OpenASE/blob/v0.9.20/ROADMAP.md)
for client and directory checks.

## 0.9.19 — 2026-12-27

OpenASE now lists [205 profiles across 117 series](https://github.com/samhan-io/OpenASE/blob/v0.9.19/EDITIONS.md).
Each one offers a server directory, a Join command that passes a server
address to the game, or native LAN discovery.

- 111 profiles offer both a directory and Join, 8 offer a directory without
  Join, 76 support Join without a built-in directory and 10 rely on LAN
  discovery alone. Directory availability varies by game.
- Find clients that accept a server address without a status query under
  **Join by address**. The **In-game multiplayer** and **Catalog only**
  folders have been removed.
- Keep saved settings and favorites for the 554 archived profiles on disk.
  The [catalog audit](https://github.com/samhan-io/OpenASE/blob/v0.9.19/CATALOG-AUDIT-0.9.18.csv)
  records the decision for each profile.
- Bundle the 164 images used by active profiles for offline browsing.

## 0.9.18 — 2026-12-26

OpenASE now covers [759 entries across 353 series](https://github.com/samhan-io/OpenASE/blob/v0.9.18/EDITIONS.md).
The [134 new profiles](https://github.com/samhan-io/OpenASE/blob/v0.9.18/PUBLISHERS-REVIEW.md)
include Borderlands, Civilization, F1, LEGO and X-COM editions.

- Choose **In-game multiplayer → Launch game** for 59 local, 22 LAN and
  53 other in-game multiplayer profiles. Select the session inside the game.
  The number of profiles with server lists or queries remains 210.
- Launch 126 of the new profiles through Steam. The other eight require
  an executable path in **Options → Games**.
- Use 134 additional bundled images offline, bringing the total to 696.
- Check the working directory and arguments of every configured multiplayer
  profile with a test executable. Live sessions for the new titles remain
  unverified.

## 0.9.17 — 2026-12-26

OpenASE now covers [625 entries across 309 series](https://github.com/samhan-io/OpenASE/blob/v0.9.17/EDITIONS.md).
Browse the [178 new profiles by publisher](https://github.com/samhan-io/OpenASE/blob/v0.9.17/PUBLISHERS.md)
to see which games offer LAN, shared-screen or in-game multiplayer.

- Launch 175 new Steam profiles or configure a local executable. Minecraft
  Java and Bedrock use a configured launcher. World in Conflict and
  Battlefield: Bad Company 2 require separate community services.
- Bundle artwork for every entry and explain shared-screen play in English
  and French. The game browser uses 562 offline images.
- Check the usual GameSpy query port for Allied Assault, Spearhead and
  Breakthrough when adding a game address. Pass the configured player name
  to the client. All three original Windows clients joined local servers.
- Check 333networks for the original editions of IL-2 Sturmovik, KISS,
  Neverwinter Nights and Operation Flashpoint. Manual addresses remain
  available when a directory is empty.
- Ask before reinstalling the same version in interactive Windows setup.
- Update the Rust cookie dependency to 0.18.4.

- Distinguish empty directories, failed master requests and unanswered
  server queries. Explain missing client paths and launch errors in English
  and French.
- Scan release packages with ClamAV before publication and support optional
  Windows signing when an Azure signing profile is configured.

## 0.9.16 — 2026-12-21

OpenASE now covers 447 catalog entries across 215 series. 210 entries
support server lists or queries. The [edition guide](https://github.com/samhan-io/OpenASE/blob/v0.9.16/EDITIONS.md)
lists the available connection methods.

- Discover full-game Unreal II XMP servers using the community directory.
  Keep demo sessions separate and query each listed UDP port.
- Launch the Act of War: High Treason demo, Age of Empires II Trial,
  Line of Sight: Vietnam demo and Saturday Night Speedway. Select a
  session in the installed client where available.
- Launch Lionheart, Scrabble v2.0, the Japanese PC edition of F.E.A.R. 2
  and Dawn of Magic 2. The original Dawn of Magic 2 servers have closed.
- Launch Baseball Mogul 2010 for multiplayer leagues from the installed client.
- Launch Marvel: Ultimate Alliance (Windows, 2006) from a configured path.
  Its original GameSpy service has closed.
- Explain the limits of 48 catalog entries in English and French, including
  console editions, demos and games with documented same-computer play.
- Bundle 386 images for all 447 entries. 428 use game or series artwork
  and 19 use thematic symbols. Icons work offline on first launch.
  Local artwork keeps priority. Remove the icon download settings.
- Discover Tesseract servers and show live status, including map, game mode,
  capacity and password protection. Join displays the game address.
- Launch seven more PC clients, including Axis & Allies, Bet on Soldier,
  Leadfoot, Rainbow Six: Covert Ops Essentials, Warmonger, SBK '09 and
  FIFA Manager 10. The official FIFA Manager 10 service has retired.

## 0.9.15 — 2026-12-20

OpenASE supports server queries or listings for **209 games and editions**.
The [full catalog](https://github.com/samhan-io/OpenASE/blob/v0.9.15/EDITIONS.md)
also includes 147 clients that use their own multiplayer menus.

- Add GameSpy status by query address for AquaNox, Dirt Track Racing II,
  F1 1999-2000 Compilation and Line of Sight: Vietnam. Join displays the
  reported game address for manual connection.
- Query Legends of Might and Magic, Star Wars: Republic Commando,
  Terminator 3 and THUG Pro by address. Use the advertised game port
  for Legends of Might and Magic instead of the query port.
- Add 32 client launches, including FlatOut 2, Faces of War, Kohan,
  StarCraft, Saints Row 2, Sniper Elite, Deer Hunter 2005 and Risk II.
  Choose a session in the game. Online service availability varies.
- Add a separate opt-in for artwork from game projects, GOG and Flathub.
  The 40 images cover 51 entries. Local icons take priority.
- Add Steam artwork for 146 more entries, including retail games and demos.
  Keep artwork separate from the Steam application used for launching.

## 0.9.14 — 2026-12-20

OpenASE now covers [447 entries across 215 series](https://github.com/samhan-io/OpenASE/blob/v0.9.14/EDITIONS.md).
Of these, **201** support server queries or listings.

- Add 52 Steam editions. Query Team Fortress 2 and Quake Live by address,
  on the LAN or through Steam lists. Use the other 50 entries to launch
  multiplayer clients, including legacy LAN games and retired services.
- Offer optional downloads of missing game icons from Steam, with a local
  cache. Enable **Options → General → Download missing game icons from Steam**.
  Local artwork still takes priority.

Steam server lists need a Web API key. Direct queries work without one.
See the [multiplayer notes](https://github.com/samhan-io/OpenASE/blob/v0.9.14/MULTIPLAYER.md)
for LAN requirements and retired services.

## 0.9.13 — 2026-12-18

OpenASE now includes **395 catalog entries** in 215 series. **199** have
server queries or listings. See the [edition inventory](https://github.com/samhan-io/OpenASE/blob/v0.9.13/EDITIONS.md).

- Browse SA-MP/open.mp and VC:MP servers. Join manually with the appropriate client.
- Identify Counter-Strike 2 and Global Offensive separately. Add server queries
  for Half-Life Deathmatch: Source, Sven Co-op and Black Mesa.
- Add in-game launch options for GTA editions, community clients and Counter-Strike Nexon.

- Browse Red Faction servers, check live status and pass the server address to
  Dash Faction or Alpine Faction. Show public lobbies for Crysis, Crysis Wars
  and Need for Speed World.
- Add [multiplayer editions](https://github.com/samhan-io/OpenASE/blob/v0.9.13/MULTIPLAYER.md) across seven series. Launch a
  configured client or a linked Steam game and choose the session in-game.
  Distinguish original service closures from server availability.

- Show local game icons in the tree, server list and favorites. Use executable
  resources, Steam's local cache or a custom image in Options → Games.
  Keep the initials when no image is available.

- Add [140 catalog entries](https://github.com/samhan-io/OpenASE/blob/v0.9.13/CATALOG.md), including 17 games with direct server queries
  and seven with public server lists. Add DarkPlaces status queries for Xonotic
  and Nexuiz.
- Discover Alien Arena through both masters, launch the client and separate its status and player
  rows from Quake II and QFusion. Add direct status for Battlefield 2142,
  Contract Jack, Deer Hunter 2004, F.E.A.R. Perseus Mandate, Unreal Tournament 3
  and Vietcong 2. Read UT3 maps and modes from session properties.
- Browse and filter local server snapshots separately from live results.

- Query the original Windows Medal of Honor: Allied Assault multiplayer demo
  by game address or on the LAN. Keep direct launch available alongside Add.
  Separate demo builds from retail and Breakthrough responses.

- Start Rise of Nations from Legacy games or Add Server, then select the
  session in the game's multiplayer menu.
- Open Add Server directly from each of the ten IPv4 launch entries.
- Show a configuration hint when a configured game executable is missing.

## 0.9.12 — 2026-12-17

OpenASE now supports server queries or listings for **170 of 181 catalog entries**,
up from 144. Ten more editions can launch by address without server status.
Their launch arguments were checked on Windows. In-game verification is pending.

### Changes

- Launch ten legacy clients by IPv4 from Add Server when no status query
  is available. The Join button starts the game without adding a favorite.
- Query SDK test by game address and keep its query port out of LAN broadcasts.
- Query DirectPlay sessions by address for Age of Empires II, The Conquerors,
  Cossacks, Praetorians, its multiplayer demo and Age of Wonders: Shadow Magic.
  OpenASE shows the first matching session. Join from the game's multiplayer menu.
- List Freelancer servers from FLServer and refresh their status over DirectPlay.
  Select the server in the LAN list after starting the client.
- Query classic Multi Theft Auto, Medal of Honor: Breakthrough Demo and
  Half-Life 2 multiplayer mods by address or on the LAN.
- Distinguish classic MTA from San Andreas by version and game type.
- Browse Unreal Tournament 2004 servers using the older GameSpy protocol.
  The native browser keeps its own query port.
- Add direct and LAN queries for the Enemy Territory Map Test, Savage demo
  and Battlefield Vietnam SDK test. Avoid identifying special editions
  from executable names shared with the full games.
- Give Tactical Ops a separate server list filtered by game type from
  the 333networks Unreal Tournament directory. Support direct and LAN queries.
- Add direct queries for Medal of Honor: Pacific Assault and its d1.00 demo.
  Detect the query port 97 above the game port and prefer the reported game port.
- Query Sacred Underworld and Splinter Cell: Pandora Tomorrow by address
  or on the LAN. Keep the query address for refresh and use the advertised
  game port when joining.
- List Soldier of Fortune 2 MP Test servers from the 1fx master. Separate
  protocol 2001 from the retail versions in direct and LAN queries.
- Add LAN and direct queries for the F.E.A.R., Tribes: Vengeance,
  No One Lives Forever 2 and Serious Sam: The Second Encounter demos.
- Look up Battlefield 2 Demo servers by query address. The Join action
  shows the game address for manual entry in the demo.
- Skip filename-only detection when a demo shares its executable name
  with the full game.

## 0.9.11 — 2026-12-16

OpenASE now supports server queries or listings for **144 of 181 catalog entries**,
up from 87 in 0.9.10. Some games need a server address or a LAN host.
Support for a query does not guarantee that the original client can join.

### Browsing and joining

- Sort games A–Z by name in the sidebar, game pickers, setup wizard and
  command-line list. Keep the existing groups and default game.
- Confirmed that the original Allied Assault, Spearhead and Breakthrough
  clients joined password-protected local OpenMoHAA servers on Windows.

### Games and server discovery

- Add LAN and direct queries for the Battlefield 1942 multiplayer and
  Secret Weapons demos, GTA3:MTA, both Splinter Cell Chaos Theory modes,
  legacy Soldiers: Heroes of WWII, Novawar and DzWords.
- Check map, extension, mode and version before matching a Secret Weapons
  demo server. Use the demo registry entry for automatic detection to avoid
  offering the retail executable with the same filename.
- Add direct and LAN queries for Baldur's Gate, Baldur's Gate 2, Throne of
  Bhaal, Deer Hunter 3–5, Trophy Hunter 3, Wild Wings, Red Ace Squadron,
  Rally Masters, RalliSport Challenge, Universal Combat, Battlecruiser
  Millennium Gold and New World Order.
- Use the catalog to discover GameSpy games on LAN. Query shared ports
  once and identify the game from its reply before offering a client.
- Add direct and LAN queries for original IL-2 Sturmovik, Renegade demo,
  Terminus, IGI2, Purge Jihad, Xpand Rally, Scrapland and Cross Racing
  Championship 2005, including demos of the last five games. Match editions
  by game identifier or version and show compatible CRC hosts to both clients.
- Show Soldat lobby entries without a ping. Add LAN and direct queries for
  Chaser, the Chaser demo, Chrome, Painkiller and Scorched3D.
- Add direct queries for Laser Arena and the Aliens vs. Predator 2 demo.
  Launch both AvP2 editions through the adjacent LithTech engine.
  These launch commands still need in-game confirmation.
- Browse WON2 servers for retail Half-Life, Counter-Strike, Day of Defeat
  and Gunman Chronicles. Keep their queries and launch settings separate
  from the Steam editions.
- Add Nerf ArenaBlast through 333networks or by game or query address.
- Pass the server address before extra command-line flags when joining SWAT 4.
- Discover Unreal II XMP and demo servers on the LAN, query them by address
  and join with the matching client. Show XMP players even when IDs are zero.
- Query historical QFusion servers by address and on the LAN. Ask dpmaster
  for protocols 42 and 43.
- Discover classic Operation Flashpoint and Resistance separately on the LAN.
  Add classic servers by game address and launch OperationFlashpoint.exe.
- Browse Beamdog's Neverwinter Nights: Enhanced Edition sessions separately
  from classic Neverwinter Nights. Select the matching client for each edition.
- Add KISS: Psycho Circus servers by game port and launch the game with
  optional player name and password.
- Query Codename: Outbreak by GameSpy address. Join uses the game port
  reported by the server and stays unavailable until that port is known.
- Discover Codename Eagle servers through CEServers and query their fixed
  GameSpy port while keeping the public game address for Join.
- List IL-2 Sturmovik: Forgotten Battles / 1946 servers from JoinGameServers.
  Check the reported game version before connecting.
- Query Neverwinter Nights servers by address and show the reported module,
  player counts and build when available.
- Let Multi Theft Auto handle authentication when its startup URI would
  truncate or misread a password.

## 0.9.10 — 2026-12-13

- Choose master servers per game in **Options > Games > Master servers**.
  Add or remove sources, disable automatic discovery or restore the defaults.
  Click **OK**, then press **F5** in the game's server list to refresh.
- Expand Quake II discovery with Telefragged and the [Q2Servers text list](https://q2servers.com/?raw=1).
  OpenASE merges duplicate addresses across sources.
- Show Shogo server names, maps and player counts from ShogoServers.
- Look up classic Battlezone II and Blood 2 servers on 333networks.
  Shogo and Blood 2 can also query their dedicated GameSpy ports.
- Add direct server queries and joining for the UT2003 and UT2004 demos.
  Put the server address before launch switches and recognize UT2003's
  password flag.
- Discover Giants: Citizen Kabuto 1.5 servers through the community directory
  and refresh their status over DirectPlay 8.
- Discover Operation Flashpoint: Resistance servers through OFP is not dead.
  Query the adjacent GameSpy port and join on the listed game port.
- Pass optional passwords to F.E.A.R. and Multi Theft Auto: San Andreas.

## 0.9.9 — 2026-12-12

- Add per-game extra launch arguments in Options > Games. These are passed to
  the configured executable before the standard Join arguments.
- Discover Command & Conquer: Renegade servers through the Tiberian Technologies
  GameSpy master and use each server's advertised game port when joining.
- Discover Descent 3 servers on the local network.
- Import compatible filter definitions from a local text file into My filters.
- Add 105 legacy catalog entries, including demos and older editions. Enable
  queries by address for America's Army 2.8.5, Devastation, Far Cry and
  KISS: Psycho Circus.
- Discover Aliens vs. Predator 2 servers through the AVPUNKNOWN master list.
- Find Far Cry servers on JoinGameServers and on the local network.
- Show America's Army 2.8.5 servers from AAO285.gg with map and player counts.
  Directory entries have no measured ping.
- Discover Devastation servers on the local network and merge duplicate replies.
- Pass passwords when joining Allied Assault, Spearhead and Breakthrough. Add
  a manual password prompt for servers that do not advertise password protection.

## 0.9.8 — 2026-12-10

- Discover servers for Star Trek: Elite Force II and Descent 3. Descent 3 uses
  the community list used by its open-source client and queries the game ports
  directly for current status.
- Auto-Search recognizes OpenArena installed through WinGet, legacy Urban Terror,
  Gore, Global Operations, the original Turok 2 multiplayer client, and Tribes:
  Vengeance. Registry values can also point straight to an executable.
- Correct Join arguments for both No One Lives Forever games, Gore, Vietcong,
  and Tribes: Vengeance.

## 0.9.7 — 2026-12-10

- Discover servers for Daikatana and SiN through Maraakate's GameSpy master.
- Use `master.333networks.com` as the sole server list source for Medal of Honor:
  Allied Assault, Spearhead, and Breakthrough. Auto-Search recognizes the original
  Windows executables for the two expansions.
- Show readable names for reported multiplayer modes across 25 games. Bridge
  Commander now reads the mode from the rule its servers use.
- Detect more Windows installations through the registry, including GOG, Steam,
  and original installer entries.
- Use the direct join option for Serious Sam: The First Encounter and The Second
  Encounter, with support for server passwords.

## 0.9.6 — 2026-11-11

A lighter client for the 17 games listed by 333networks, after feedback from its admins.

### Changes
- **The list comes from 333networks' data, with no query per server.** Name, map, players,
  game type and country are shown straight from the JSON API. OpenASE no longer sends UDP
  queries to every listed server on each refresh; Ping shows "—" until a server is queried.
- **Servers are queried on demand**: when you select one, join it, refresh it, or refresh
  your favorites. The new **Server > Ping visible servers** queries only the rows on
  screen (60 at most).
- **Pages of 100 servers**, busiest first, instead of up to 1000 at once. The next page
  loads when you reach the end of the list or click "Load more servers". Each page is
  cached for 7.5 minutes and only one request runs at a time.
- A listed server that does not answer keeps its name and map and shows 100% packet loss.
- The Location column shows the country when a server only reports a numeric region.

### Removed
- The `\sync\` master request (0.9.3). It is meant for master-to-master synchronisation,
  not for clients; it was already unused since 0.9.4.

## 0.9.5 — 2026-11-08

### Changes
- **UT2004 list from 333networks' UT2004 JSON API**
  (https://ut2004master.333networks.com/json/ut2004) instead of its UE2 master on TCP
  28902, same rules as the other 333networks games (7.5-minute cache, OpenASE User-Agent).
  The OpenSpy UE2 master is still used as a second source.

## 0.9.4 — 2026-11-08

### Changes
- **333networks lists come from its JSON API**: at 333networks' request, the 16 games it
  lists now use https://master.333networks.com/json/ (served by its web server) instead of
  the master on TCP 28900, which stays free for game clients. One request per game, cached
  for 7.5 minutes (their refresh interval), with an `OpenASE` User-Agent. Help > About
  credits the community master servers, as the API terms ask.

## 0.9.3 — 2026-11-08

### Changes
- **One request for all 333networks games**: the 16 games listed by
  master.333networks.com (UT99, Unreal, Deus Ex, Rune, MOHAA, Soldier of Fortune...) now
  get their lists with a single `\sync\` request, cached for 5 minutes, instead of one
  `\list\` request per game. OpenASE identifies itself with `\msid\OpenASE\`. Suggested by
  333networks.

## 0.9.2 — 2026-11-08

### Fixes
- **Unreal engine servers added with their game port** (UT99, Unreal, Deus Ex, Rune,
  Wheel of Time, Mobile Forces, UT2003, UT2004, SWAT 4, Tribes: Vengeance) are now queried
  on their query port. Players usually share the game port (for example `ip:7777`), and
  querying it made the server open and drop a dead connection on every refresh. Add server
  and list imports check port + 1 once and keep it when that server reports the given port
  as its game port. Favorites saved with a game port are moved once, at the next start.
  Thanks to 333networks for spotting and helping debug this.

## 0.9.1 — 2026-11-08

### New
- **Windows installer**: `OpenASE-v0.9.1-windows-x64-setup.exe`, built with Inno Setup.
  Installs per user by default (no administrator prompt), adds a Start menu entry and an
  optional desktop shortcut, upgrades older installs in place, and keeps your settings when
  uninstalled. English and French. The portable zip is still published.
- **SHA256SUMS.txt** is attached to every release with the checksum of each package.
- Package manager manifests (winget, Scoop) can now be generated from `packaging/`.

### Changes
- The website moved to **https://openase.org**. The Help menu and About window link there.
- **Friend sounds on Linux and macOS**: .wav files and the default notification sound now
  play there too, with the system's own player (pw-play, paplay or aplay on Linux, afplay
  on macOS).

### Known issues
- The installer and the program are not code-signed yet, so Windows SmartScreen may warn
  before running them ("More info" > "Run anyway").

## 0.9.0 — 2026-11-08

70 games (up from 59) and 15 query protocols (up from 9).

### New games
- **Starsiege: Tribes** and **Tribes 2**: their own binary protocols. Lists come from
  the community masters (tribes1.co, pu.net) and TribesNext.
- **DOOM 3** and **Quake 4**: id Tech 4 protocol and the id masters.
- **Soldier of Fortune**: GameSpy query, lists from 333networks, errorist and OpenSpy.
- **Savage: The Battle for Newerth**: its own protocol, list from Savage DRX.
- **Rainbow Six 3: Raven Shield**: its own protocol, list from OpenRVS.
- **Ghost Recon** and **The Sum of All Fears** (and their demos): query only. No master
  is left, so add servers by hand or find them on the LAN.

### New features
- **English and French interface**: Options > General > Language. "System" follows
  the language of your operating system.
- **Customizable toolbar**: show, hide and reorder the buttons in Options > Toolbar,
  or right-click the toolbar.
- **A sound per friend**: in the Friends window, each friend can have the default
  sound, no sound, or a .wav file (.wav playback is Windows only).
- **Colors tab** in Options: list background, alternating rows, selection, text, and
  Quake color codes on or off.

### Known issues
- The Join command of many new games is not tested with the game installed yet.
  Help is welcome: [issue #1](https://github.com/tsautier/OpenASE/issues/1).
- Rogue Spear, Urban Ops and Black Thorn are not supported: no live server and no
  documented protocol.

## 0.8.1 — 2026-11-08

### Fixes
- Server and player names sent as UTF-8 or as Russian Windows-1251 now display
  correctly, instead of garbled text such as "CafÃ©" or "Ðóññêèé".
- The "Update available" window and other dialogs are no longer stretched with
  empty space.

## 0.8.0 — 2026-11-08

Back to the full ASE list: 59 games (up from 14) and 9 query protocols.

### New games
- **Steam**: Half-Life, Condition Zero, Opposing Force, Deathmatch Classic, Ricochet,
  Counter-Strike: Source, Day of Defeat: Source, Half-Life 2: Deathmatch.
- **Quake 3 engine**: Call of Duty: United Offensive, Star Trek: Elite Force,
  Soldier of Fortune II (community masters).
- **Quake 2 and QuakeWorld protocols**: QuakeWorld, Quake 2, Kingpin.
- **20 GameSpy v1 games** from 333networks and OpenSpy: Unreal, Deus Ex, Rune,
  Wheel of Time, Mobile Forces, Serious Sam 1 and 2, No One Lives Forever 1 and 2,
  Heretic II, Gore, Drakan, Turok 2, Global Operations, Vietcong, Bridge Commander,
  Medal of Honor: Allied Assault, Spearhead and Breakthrough, Battlefield 1942.
- **Unreal Engine 2 protocol and master**: Unreal Tournament 2003 and 2004.
- **The ASE protocol** and the Multi Theft Auto: San Andreas master.
- **GameSpy v2/v3 queries and the encrypted GameSpy master**: Battlefield 2,
  Battlefield Vietnam, Halo and Halo Custom Edition, SWAT 4, Tribes: Vengeance,
  F.E.A.R., Star Wars: Battlefront.

### Fixes
- Packet loss no longer counts servers that rate-limit queries (MTA) or ignore the
  short ping request (Elite Force, NOLF 2).

## 0.7.0 — 2026-11-07

### New games
- Star Wars Jedi Knight II: Jedi Outcast, Jedi Academy, Return to Castle Wolfenstein.
- Team Fortress Classic and Day of Defeat (Steam list).

### New features
- Linux AppImage and macOS builds next to Windows, smaller release binaries.
- Auto-Search finds native Linux and macOS game binaries.
- `CONTRIBUTING.md` with a guide to adding a game, issue and pull request templates.

### Removed
- The Python prototype. It remains in the git history.

## 0.6.0 — 2026-11-07

First public release: 9 games (Quake 3, Urban Terror, OpenArena, Wolfenstein: Enemy
Territory, Call of Duty 1, 2 and 4, Unreal Tournament, Counter-Strike 1.6) and the
ASE experience:

- Quake 3, GameSpy and Valve A2S query protocols, several masters per game.
- Ping, Flux and Packet Loss from several samples per server.
- The ASE filter tree with game types, mods, maps and per-game settings.
- Favorites1..8, Friends1..4, Special lists, LAN servers, custom and color filters.
- Join with double-click or Enter, Find player, friends tracking with a notice.
- Location column and country filter (DB-IP GeoIP, monthly download).
- Profile export/import, server list save/import, update check, first-run wizard.
- Windows build, website with manual.

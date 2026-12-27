# Additional games

These 140 entries supplement the original 181 entries. See also the
[58 further multiplayer editions](MULTIPLAYER.md). All can be looked up
by directory identifier in a local server snapshot if the file contains that
identifier. The development build supports status queries for 26 of them. Crysis uses the
[CryMP directory](https://crymp.org/api/servers). Another 50 entries support manual
client launch. The other 63 entries remain catalog-only. A status reply does not
confirm that a client can join.

The December 17, 2026 comparison used a 100-record game directory sample and
a snapshot containing 107 distinct tags. It counts editions separately and
groups Painkiller Overdose aliases. Existing games, service and patch records,
development tags and ambiguous names such as `wolf` were excluded.
The snapshot viewer still shows unrecognized tags.

Public lists checked on December 17, 2026 include
[DPMaster](https://dpmaster.deathmask.net/), master.smokin-guns.org and
333networks ([POSTAL 2](https://master.333networks.com/json/postal2),
[Undying](https://master.333networks.com/json/undying)).
For [Alien Arena](https://alienarena.org/), the two masters returned 20
unique addresses. The Windows client joined a public server and a second
status query confirmed the player on dm-dynamo. The client accepts the [connect command](https://github.com/alienarena/alienarena/blob/b73f7769e4b65407f0dd231d9922f810fa2451d1/CMD.md#connection-commands).

For status by address, use the query port. Ports observed on December 17,
2026 include 29900 for Battlefield 2142, 27897 for Contract Jack, 34567 for
Deer Hunter 2004, 27890 for Perseus Mandate, 6500 for UT3 and 19967 for
Vietcong 2. Individual servers can use different ports. For Battlefield 2142,
Deer Hunter 2004 and Vietcong 2, Join shows the reported game address
for manual connection. For UT3, refresh the server to obtain its game port,
then use Join with `UT3.exe` or enter the displayed `open IP:port` command
in the console. Contract Jack and Perseus Mandate support status only.

## Tesseract

OpenASE requests the server list from `master.tesseract.gg:41999` over TCP.
It reads only the IPv4 address and port in each `addserver` record.
The [game protocol](https://github.com/metasolders-lab/Tesseract/blob/aa942cee76ce333838b990ed2ecdea1a6ed97c15/src/game/server.cpp#L3699-L3729)
uses the game port for UDP status. Double-click a refreshed row to see
the address for manual connection. On December 20, 2026 all four listed
servers answered, including three sharing one IP on ports 42000–42002.
Joining with the client remains unverified.

## Manual launches verified against documentation on December 20, 2026

Configure the Windows executable for each game. The MobyGames and PCGamingWiki
links in the table document the original modes for Axis & Allies, Bet on Soldier,
Leadfoot, Rainbow Six: Covert Ops Essentials, Warmonger, SBK '09 and FIFA Manager 10.
The Axis & Allies tag does not distinguish the two Windows releases. Both support LAN.
These profiles do not establish current service availability or client compatibility.

## PC editions reviewed on December 21, 2026

The [GameSpy directory](https://network-memories.com/projects/openspy/marvlegpcam)
uses the earlier name Marvel Legends. [John Scalzo, Gaming Target, April 27, 2006](https://gamingtarget.com/article.php?artid=5279)
documents its release title, Marvel: Ultimate Alliance. Configure the 2006
Windows client for manual launch. The 2016 reissue is a separate edition.

The following Steam listings describe single-player Windows games. Their
feature lists document no network mode. The years below are the release
years shown on Steam.

| Game | Publisher and Steam listing |
| --- | --- |
| Darkness Within 2: The Dark Lineage | [Iceberg Interactive, 2010](https://store.steampowered.com/app/298950/) |
| Death Track: Resurrection | [Fulqrum Publishing, 2009](https://store.steampowered.com/app/7840/) |
| Nancy Drew Dossier: Resorting to Danger! | [HeR Interactive, 2009](https://store.steampowered.com/app/42200/) |
| Runaway: The Dream of the Turtle | [Focus Entertainment, 2007](https://store.steampowered.com/app/7220/) |
| Safecracker: The Ultimate Puzzle Adventure | [THQ Nordic Mobile, 2006](https://store.steampowered.com/app/3260/) |
| Woody Two-Legs: Attack of the Zombie Pirates | [Nitro Games, 2010](https://store.steampowered.com/app/49320/) |

Two demo identifiers also remain catalog-only. [Gaijin Entertainment](https://store.steampowered.com/app/45300/)
reports that multiplayer support ended for Wings of Prey. The listing does
not establish whether the demo ever supported multiplayer. [Prime Matter](https://store.steampowered.com/app/3270/)
describes multiplayer in Painkiller Overdose without specifying which modes
shipped in the German demo. The full game's launch profile applies only to
the retail identifiers.

Two listings document play on one computer. Neither source identifies the
directory tag or verifies a network mode for it.

- [PCGamingWiki, June 21, 2026](https://www.pcgamingwiki.com/wiki/Pipe_Mania)
  lists two-player local co-op and versus play for the 2008 Windows release
  of Pipe Mania. The `PipeMania` entry omits the release year.
- [Atari, Parker Brothers Classic Card Games, 2004, pp. 8–9](https://ftpmirror.your.org/pub/misc/ftp.atari.com/manuals/pc/classic_games_galore/ccg_manual_enu.pdf#page=5)
  shows a multiplayer option in Rack-O and explains hot-seat play for the
  collection. The `racko` entry does not specify the collection.

## GameSpy additions on December 20, 2026

Use **Add Server** with the query port. On a successful refresh, **Join**
shows the address to enter in the multiplayer client. OpenASE requires a
matching game identifier and a valid game port reported by the server.
There is no automatic server list or client launch for these four games.

AquaNox answered on UDP 30510 and reported game port 30500. Dirt Track
Racing II, F1 1999-2000 Compilation and Line of Sight: Vietnam did not
answer the direct checks. [Local protocol tests](rust/tests/next_games.rs)
cover their GameSpy rules from the December 17 snapshot, including
mismatched editions and invalid game ports. The ports below are examples.

### Four further query profiles

All three Legends of Might and Magic servers checked on December 20 returned
UDP 29801 in `hostport` and 29800 in `gameport`. OpenASE uses the latter
for manual connection. Star Wars: Republic Commando, Terminator 3 and THUG Pro
did not answer the live checks. Their [tests](rust/tests/next_games.rs) use
fields from the December 17 snapshot. Replies without an explicit game name
must match the recorded version or group and game-specific fields.

### Launching multiplayer clients

The Steam links in the table identify the newly supported clients. Choose
**In-game multiplayer → Launch game**. Select the session in the client.
Use the original BioShock 2 multiplayer component, not the remaster.
The availability of a Steam client does not guarantee a working online
service. Delisted games may require an existing license or a configured
executable. Faces of War, FlatOut 2 and Kohan also list LAN play on Steam.

#### Six clients requiring a configured executable

Choose the local PC executable in game settings. OpenASE launches it without
a server address. The sources below document multiplayer modes. No live
sessions were verified for these six clients on December 20, 2026.

- The [Deer Hunter 2005 manual](https://ftpmirror.your.org/pub/misc/ftp.atari.com/manuals/pc/deer_hunter_2005/instruction_manual.pdf#page=7)
  describes **Join → Local**. The [Risk II manual](https://ftpmirror.your.org/pub/misc/ftp.atari.com/manuals/pc/risk_2/manual.pdf#page=9)
  documents LAN games.
- [GamersFirst](https://www.gamersfirst.com/fallenearth/news/2021/10/27/classic-fallen-earth-mayhem-returns)
  announced the return of Fallen Earth Classic servers on October 27, 2021.
  The publisher [reported an outage on July 21, 2026](https://www.gamersfirst.com/fallenearth/news/2026/7/21/fallen-earth-servers).
  Check availability before launching. The [Gore community](https://www.goreultimatesoldier.com/) documents
  multiplayer updates for Special Edition.
- PCGamingWiki lists multiplayer for the PC versions of
  [American Wasteland](https://www.pcgamingwiki.com/wiki/Tony_Hawk%27s_American_Wasteland)
  and [Pro Skater 4](https://www.pcgamingwiki.com/wiki/THPS4).

#### PC editions checked on December 20, 2026

- LAN play is documented for [Battlestations Midway](https://support.na.square-enix.com/document/manual/986/bsm_pc.pdf#page=17),
  [OutRun2006](https://db.hfsplay.fr/files/2023/08/26/Outrun_2006-_Coast_2_Coast_USA_i4GXHOg.pdf#page=11),
  [Saints Row 2](https://www.gog.com/en/game/saints_row_2),
  [Sniper Elite](https://www.gog.com/en/game/sniper_elite_berlin_1945),
  [SpellForce](https://www.mobygames.com/game/11742/spellforce-the-order-of-dawn/)
  and [StarCraft](https://news.blizzard.com/en-us/article/20674424/starcraft-brood-war-patch-1-18-patch-notes).
  The Saints Row 2 and Sniper Elite notices cover the GOG editions.
- For [Universal Combat Special Edition](https://3000ad.com/faq/uc/),
  select `UCSEMP.EXE`. Configure the original SpellForce executable
  separately from the Platinum bundle.
- [Juiced](https://www.pcgamingwiki.com/wiki/Juiced) and
  [MotoGP 08](https://www.pcgamingwiki.com/wiki/MotoGP_08) used the retired
  GameSpy service. Launching the client does not restore matchmaking.

All nine launch paths were tested with a substitute executable. Joining
a session with these editions still needs verification.

See the [game definitions](rust/src/additional_games.json) for exact settings.

| Game or edition | Directory identifiers | Server support |
| --- | --- | --- |
| Act of War: High Treason Demo | `actofwarhtd` | [LAN (Rainier, WorthPlaying, 2006-03-09)](https://worthplaying.com/article/2006/3/9/news/31648-act-of-war-high-treason-demo-available-now/) |
| Age of Empires II Trial | `aoe2demo` | [In-game, originally MSN Gaming Zone (Tweakers, 1999-10-28)](https://tweakers.net/nieuws/6417/age-of-empires-ii-demo-released.html) |
| Alien Arena | `alienarena` | Public list and status |
| Ankh: Reverse the Curse | `AnkhReversetheCurs` | Catalog only |
| Aquanox | `aquanox` | GameSpy by address (UDP 30510), manual join |
| Armored Fist 3 | `ArmoredFist3` | [In-game multiplayer](https://store.steampowered.com/app/32710/) |
| Assult (Wii) | `assultwii` | Catalog only |
| Axis & Allies | `axisallies` | [LAN (1998)](https://www.mobygames.com/game/1918/axis-allies/) and [LAN (2004)](https://www.mobygames.com/game/17638/axis-allies/) |
| Baseball Mogul 2010 | `baseballmogul2010` | [In-game multiplayer leagues (Windows, March 2009, publisher description archived by MobyGames)](https://www.mobygames.com/game/157126/baseball-mogul-2010/) |
| Battlefield 2142 | `stella` | Status by address |
| Battlestations Midway PC | `bsmidwaypc` | [LAN](https://store.steampowered.com/app/6870/) |
| Bet on Soldier | `betonsoldier` | [LAN](https://www.mobygames.com/game/19391/bet-on-soldier-blood-sport/) |
| BioShock 2 Multiplayer | `bioshock2mp` | [In-game multiplayer](https://store.steampowered.com/app/8850/) |
| Call of Duty 2: Big Red One (PS2) | `codbigredps2` | Catalog only |
| Call of Duty: Black Ops Multiplayer | `s_BlackOpsMultipla` | [In-game multiplayer](https://store.steampowered.com/app/42710/) |
| Casino Tournament (Wii) | `casinotourwiiam` | Catalog only |
| chess revolution mac | `chessrevmac` | Catalog only |
| Civilization Revolution (Asia) (PS3) | `civrevasiaps3` | Catalog only |
| Clive Barker's Undying | `undying` | Public list and status |
| Command & Conquer 3: Kane’s Wrath | `cc3kwcdam` | [In-game multiplayer](https://store.steampowered.com/app/24810/) |
| Conflict: Global Storm PS2 | `conflictsops2` | Catalog only |
| Conflict: Special Ops PC | `conflictsopc` | Catalog only |
| Contract Jack | `contractjack` | Status by address |
| Crysis (PC) | `crysis` | CryMP directory |
| D-Day: 1944 Battle of the Bulge | `ddayxp1` | Catalog only |
| Darkness Within 2: The Dark Lineage | `DW2TheDarkLineage` | Catalog only |
| Dawn Of Magic 2 | `DawnOfMagic2` | [Official service retired](https://www.pcgamingwiki.com/wiki/Dawn_of_Magic_2) |
| Death Track: Resurrection | `dtrackres` | Catalog only |
| Deca Sports 3 (Europe) (Wii) | `decsprt3euwii` | Catalog only |
| Deer Hunter 2004 | `dh2004` | Status by address |
| Deer Hunter 2005 | `dh2005` | LAN |
| Delta Force: Black Hawk Down (PS2) | `blkhwkdnps2` | Catalog only |
| Digimon Championship (DS) | `digichampds` | Catalog only |
| Dirt Track Racing II | `dtr2` | GameSpy by address (UDP 32140), manual join |
| Dragon Quest Monsters: Joker 2 (DS) | `dqmonjoker2ds` | Catalog only |
| F.E.A.R. 2: Project Origin (PC, Japan) | `poriginpcjp` | [In-game multiplayer](https://www.ark-pc.co.jp/i/50201546/) |
| F1 1999-2000 Compilation | `f1comp` | GameSpy by address (UDP 34297), manual join |
| Faces of War | `facesofwar` | [LAN](https://store.steampowered.com/app/289300/) |
| Fallen Earth | `fallenearth` | In-game multiplayer |
| FEAR Perseus Mandate (PC) | `fearxp2` | Status by address |
| FIFA Manager 10 | `fifaman10` | [Official service retired](https://www.pcgamingwiki.com/wiki/FIFA_Manager_10) |
| Final Fantasy III (DS) | `ffantasy3ds` | Catalog only |
| FlatOut 2 (PC) | `flatout2pc` | [LAN](https://store.steampowered.com/app/2990/) |
| FX Training DS (DS) | `fxtrainingds` | Catalog only |
| GameSpy Poker | `gspoker` | Catalog only |
| GameSpy Reversi | `gsreversi` | Catalog only |
| Gem Shop | `gemshop` | Catalog only |
| Ghost Recon Advanced Warfighter | `ghostraw` | [In-game multiplayer](https://store.steampowered.com/app/13640/) |
| Ghost Recon: Advanced Warfighter 2 | `greconawf2` | [In-game multiplayer](https://store.steampowered.com/app/13510/) |
| Gore Special Edition | `gorese` | In-game multiplayer |
| Greed: Black Border | `greedblackborder` | [In-game multiplayer](https://store.steampowered.com/app/46400/) |
| Hard Truck Apocalypse: Rise of Clans | `hardtruckapocalyps` | [In-game multiplayer](https://store.steampowered.com/app/286810/) |
| Hasbro's Rack-O | `racko` | Catalog only |
| James Bond 007: Nightfire | `jbnightfire` | Status by address |
| Juiced (PC) | `juicedpc` | Retired service |
| Kane & Lynch 2: Dog Days (OnLive) | `knelynch2ddolam` | Catalog only |
| Kohan: Immortal Sovereigns | `kohan` | [LAN](https://store.steampowered.com/app/97110/) |
| Leadfoot | `leadfoot` | [LAN](https://www.mobygames.com/game/4300/leadfoot-stadium-off-road-racing/) |
| Legends of Might and Magic | `legendsmm` | GameSpy by address (UDP 29801), manual join |
| Line of Sight: Vietnam | `vietnamso` | GameSpy by address (UDP 13242), manual join |
| Line of Sight: Vietnam Demo | `vietnamsod` | [In-game, multiplayer demo (Rainier, WorthPlaying, 2003-03-19)](https://worthplaying.com/article/2003/3/19/news/8916-line-of-sight-vietnam-mp-demo-available-now/) |
| Lionheart | `lionheart` | [LAN](https://www.mobygames.com/game/8635/lionheart-legacy-of-the-crusader/) |
| Make Bouncy Bouncy | `makebouncybouncy` | Catalog only |
| Marvel: Ultimate Alliance (PC, 2006) | `marvlegpcam` | [Original GameSpy service retired](https://www.pcgamingwiki.com/wiki/Marvel%3A_Ultimate_Alliance) |
| Max Payne 3 Demo (PS3) | `maxpayne3ps3d` | Catalog only |
| Metal Max 3 (DS) | `metalmax3dsam` | Catalog only |
| Midnight Club 3 DUB Edition (PS2) | `mclub3ps2` | Catalog only |
| Midnight Club 4 (PS3) | `mclub4ps3` | Catalog only |
| Midnight Outlaw Illegal Street Drag Nitro Edition Demo | `moutlawned` | Catalog only |
| Minna de Aruku! Mii Walk (DS) | `mdamiiwalkds` | Catalog only |
| Monster Madness EX Demo (PS3) | `mmadexps3d` | Catalog only |
| Mortal Kombat Deception PAL (PS2) | `mkdeceppalps2` | Catalog only |
| MotoGP 08 | `motogp08d2d` | [Retired service](https://store.steampowered.com/app/21610/) |
| My Pocket World (DS) | `pocketwrldds` | Catalog only |
| Nancy Drew Dossier Resorting To Danger | `nancydrewrtd` | Catalog only |
| Need for Speed: Hot Pursuit 2 | `nfs6` | In-game multiplayer |
| Nexuiz (classic) | `nexuiz` | Public list and status |
| OutRun2006 Coast 2 Coast | `outrun06` | LAN |
| Painkiller Overdose | `poverdose`, `painkillerod` | [In-game multiplayer](https://store.steampowered.com/app/3270/) |
| Painkiller Overdose Demo (German) | `pkodgermand` | Catalog only |
| Panzer Tactics (DS) | `ptacticsds` | Catalog only |
| Picross (DS) | `picrossds` | Catalog only |
| Pipe Mania | `PipeMania` | Catalog only |
| POSTAL 2 | `postal2` | Public list and status |
| Race Driver 3 (PS2) | `rdriver3ps2` | Catalog only |
| Radiohitz: Guess That Song! (WiiWare) | `radiohitzwii` | Catalog only |
| Rainbow Six: Covert Ops Essentials | `rscovertops` | [LAN](https://www.mobygames.com/game/2759/tom-clancys-rainbow-six-covert-ops-essentials/) |
| Red Faction Guerrilla ONLIVE | `rfgrlaonliveam` | Catalog only |
| Risk II | `risk2` | LAN |
| Rocky Mountain Trophy Hunter 2003 | `rmth2003` | Status by address |
| Runaway: The Dream of the Turtle | `RunawayTDoTT` | Catalog only |
| S.C.S. Dangerous Waters | `scsdw` | [In-game multiplayer](https://store.steampowered.com/app/1600/) |
| Safecracker | `safecracker` | Catalog only |
| Saints Row 2 (PC) | `srow2pc` | [LAN](https://store.steampowered.com/app/9480/) |
| Saturday Night Speedway | `saturdayns` | [LAN, six players (PCGamingWiki)](https://www.pcgamingwiki.com/wiki/Saturday_Night_Speedway) |
| SBK '09 (PC) | `sbk09pcam` | [In-game multiplayer](https://www.mobygames.com/game/46549/sbk-09-superbike-world-championship/) |
| Scrabble v2.0 | `scrabble` | [In-game multiplayer](https://web.zone.sat.do/portal/scrabble2/start.asp) |
| Sega Rally 2 PC Demo | `srally2dmo` | Catalog only |
| Smokin' Guns | `smokinguns` | Public list and status |
| Sniper Elite (PC) | `sniperelpc` | [LAN](https://store.steampowered.com/app/3700/) |
| Soccer Jam (DS) | `soccerjamds` | Catalog only |
| Sonic Rush Adventure (DS) | `sonicrushads` | Catalog only |
| Spellforce: The Order of Dawn | `spellforce` | LAN |
| Star Wars: Battlefront - Elite Squadron (PSP) | `swbfespsp` | Catalog only |
| Star Wars: Republic Commando | `swrcommando` | GameSpy by address (UDP 11138), manual join |
| StarCraft | `starcraft` | LAN |
| Street Fighter 3 Remix (PS3) | `SF3RemixPS3mb` | Catalog only |
| Street Fighter 3 Remix (Xbox360) | `SF3RemixXboxam` | Catalog only |
| Stronghold Legends | `strongholdl` | [In-game multiplayer](https://store.steampowered.com/app/40980/) |
| Supersonic Acrobatic Rocket-Powered Battle-Cars (PS3) | `bballarenaps3` | Catalog only |
| Table Game Stadium (D3-Yuki) (Wii) | `tablegamestds` | Catalog only |
| Tales of Monkey Island: Chapter 2 - The Siege of Spin | `TalesOfMonkeyEp2` | Catalog only |
| Tecmo Bowl Kickoff (DS) | `tecmoblkickds` | Catalog only |
| Terminator 3: The War of the Machines | `terminator3` | GameSpy by address (UDP 60007), manual join |
| Tesseract | `tesseract` | [Master and UDP status](#tesseract), manual connection |
| The Lord of the Rings Online | `lotro` | [In-game multiplayer](https://store.steampowered.com/app/212500/) |
| The Movies | `TheMovies` | Catalog only |
| The Sims 3: Outdoor Living Stuff | `Sims3OutdoorLiving` | Catalog only |
| THUG Pro | `thugpro` | GameSpy by address (UDP 5153), manual join |
| Tony Hawk's American Wasteland (PC) | `thawpc` | In-game multiplayer |
| Tony Hawk's Pro Skater 4 (PC) | `thps4pc` | In-game multiplayer |
| Tremulous | `tremulous` | Status by address |
| Universal Combat: Special Edition Multiplayer | `UniversalCombatSEM` | In game |
| UNO (WiiWare) | `unowii` | Catalog only |
| Unreal Tournament 3 (PC) | `ut3pc` | [UT3.sk](https://ut3.sk/en/master-server) and u3.opnheat.net, Join after status |
| Unreal Tournament: Dreamcast | `utdc` | Catalog only |
| Unvanquished | `unvanquished` | Status by address |
| Vietcong 2 | `vietcong2` | Status by address |
| Virtua Tennis 4 | `virtuatennis4` | [In-game multiplayer](https://store.steampowered.com/app/71390/) |
| Warhammer 40,000: Dawn of War – Dark Crusade | `dow_dc` | [In-game multiplayer](https://store.steampowered.com/app/4580/) |
| Warmonger | `warmonger` | [LAN](https://www.mobygames.com/game/32163/warmonger-operation-downtown-destruction/) |
| Warsow | `warsow` | Public list and status |
| Wings of Prey Demo | `wingsofpreyd` | Catalog only |
| Woody Two-Legs: Attack of the Zombie Pirates | `WoodyTwoLegs` | Catalog only |
| World Series of Poker (PC) | `wsoppc` | Catalog only |
| Worms (WiiWare) | `wormswiiware` | Catalog only |
| WWE Smackdown vs RAW (PS2) Retail | `smackdnps2r` | Catalog only |
| X-Men Legends (PS2, PAL Spanish) | `xmenlegps2pals` | Catalog only |
| X-Men Legends PC | `xmenlegpc` | Catalog only |
| Xonotic | `xonotic` | Public list and status |

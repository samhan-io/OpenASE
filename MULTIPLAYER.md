# Multiplayer games

Historical record through 0.9.18. See the [active catalog](EDITIONS.md) for current server browser support.

Far Cry 2 now has a [community PC directory](https://longweep.net/live) in
the development build. The table below describes the original service.

## Second publisher review on December 26, 2026

The [134 additional profiles](PUBLISHERS-REVIEW.md) include 59 local, 22 LAN and
53 in-game options. Launch 126 through Steam or configure their executable.
The remaining eight require an executable path. The review also lists three
excluded games and the reasons for each decision.

## Publisher review on December 26, 2026

The [178 new profiles](PUBLISHERS.md) include 143 in-game selections, 13 LAN
profiles, 20 shared or split-screen options and two titles whose original
services have closed. The latter require a separate community setup.
175 profiles include a Steam launch ID. For World in Conflict, configure
the installed executable. For Minecraft Java and Bedrock, configure the launcher
and select the corresponding edition inside it. These profiles do not send direct Join commands.

## Steam edition review on December 20, 2026

The [OpenASE 0.9.14 catalog](EDITIONS.md) now includes the 52 Steam titles
previously marked for review. Each title links to its Steam listing there.

- Team Fortress 2 and Quake Live support server queries and connection
  arguments. A public server for each returned map, players and latency.
  Steam Web API lists require a key. Adding an address works without one.
- The other 50 launch a configured client or use Steam. Choose the session
  in the client. The launch options cover 33 in-game entries, 15 LAN entries
  and two games whose official services ended. Availability varies by edition.
- [Black Ops II multiplayer](https://steamdb.info/app/202990/) uses 202990
  instead of the campaign. [Warzone](https://store.steampowered.com/app/1962663/)
  opens [Call of Duty](https://store.steampowered.com/app/1938090/).
  For Battle.net, configure the official launcher under Options → Games.
- [Medal of Honor](https://steamdb.info/sub/8988/info/) uses 47830 for
  multiplayer. [EA](https://www.ea.com/legal/service-updates/i-q) closed
  its original service. [America's Army: Proving Grounds](https://store.steampowered.com/oldnews/?appids=203290&feed=steam_community_announcements)
  ended official service in 2022 and retained private server support at shutdown.
- LAN options include [F.E.A.R. 2](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/16450/manuals/manual_8.pdf)
  and the older [Rainbow Six titles](https://www.ubisoft.com/en-gb/help/connectivity-and-performance/article/decommissioning-of-online-services-for-older-legacy-ubisoft-games-n-to-z/000105855).
  The Japanese F.E.A.R. 2 directory record remains separate.
  Legacy games such as [Descent](https://cdn.steamstatic.com/steam/apps/273570/manuals/manual.pdf)
  may require IPX or a compatible network provider.

## OpenASE 0.9.13

The first group added 58 PC entries and updated two existing ones, Crysis and Hot
Pursuit 2. Checks below were made on December 17, 2026. A listing shows
what the directory reported at the time of the request. It does not confirm
a successful in-game connection.

## Edition checks on December 18, 2026

- [SA-MP / open.mp](https://open.mp/docs/tutorials/QueryMechanism) and
  [VC:MP](https://www.vc-mp.org/features.htm) use separate directories and UDP
  protocols. Copy the address to the appropriate multiplayer client to join.
  The directories returned 1,383 and 61 endpoints respectively during testing.
- Direct server replies verified for [CS2](https://store.steampowered.com/app/730/),
  [CS:GO](https://store.steampowered.com/app/4465480/),
  [Half-Life Deathmatch: Source](https://store.steampowered.com/app/360/),
  [Black Mesa](https://store.steampowered.com/app/362890/) and
  [Sven Co-op](https://store.steampowered.com/app/225840/).
  Steam directory queries require an API key. Joining these seven games in a
  real client remains unverified.
- Use the multiplayer menu for [Counter-Strike Nexon](https://store.steampowered.com/app/273110/),
  [GTA V Legacy](https://store.steampowered.com/app/271590/),
  [Enhanced](https://store.steampowered.com/app/3240220/),
  [GTA Connected](https://wiki.gtaconnected.com/ClientManual) or
  [FiveM](https://docs.fivem.net/). Original GTA and GTA 2 use local network play.
  GTA IV and Episodes from Liberty City refer to historical clients.
  [The Complete Edition](https://store.steampowered.com/app/12210/) removed multiplayer.
- The single-player [Far Cry Primal](https://store.steampowered.com/app/371660/)
  and [Blood Dragon](https://store.steampowered.com/app/233270/) have no separate
  multiplayer entry. Review London expansions, RAGE Multiplayer and alt:V individually
  before adding new clients. A shared executable alone does not establish compatibility.

## Four live lists

| Game | Public source | How to connect |
| --- | --- | --- |
| Red Faction | [FactionFiles tracker](https://rfgt.factionfiles.com/) | Configure AlpineFactionLauncher.exe or DashFactionLauncher.exe (1.5 or later). Join passes the [server URL](https://www.redfactionwiki.com/wiki/Red_Faction_Command_Line_Parameters) to the launcher. |
| Crysis | [CryMP](https://crymp.org/api/servers) | Use the listed address in the [CryMP client](https://crymp.org/). |
| Crysis Wars | [Crysis Wars MP](https://api.crysiswarsmp.com/servers) | Use the [community client](https://www.crysiswarsmp.com/) for the multiplayer component of Warhead. |
| Need for Speed World | [WorldUnited launcher directory](https://api.worldunited.gg/serverlist.json) | Select the same server name in the [Soapbox Race World launcher](https://soapboxrace.world/). The listed service port belongs to the launcher. |

Red Faction uses direct UDP status queries. The other three lists show service
data without a ping. World player counts come from known public status endpoints.
OpenASE does not handle accounts, install patches or download game clients.

## In-game multiplayer

Choose a game in this folder, then **Launch game**. Set the executable under
**Options → Games**. For linked Steam editions, leaving this path empty opens
the game through Steam. An installed copy and any required accounts are still
needed. The game or launcher handles multiplayer. OpenASE does not query these
65 editions or join a server automatically.

- **LAN** identifies a local network mode. Older releases may require IPX,
  DirectPlay, a patch or a compatible network provider.
- **In game** indicates a multiplayer mode in the client. Availability depends
  on the edition and platform.
- **Original service closed** records historical support. A community service
  may be required. Launching the game alone does not restore online play.

| PC game or edition | Multiplayer | Steam edition |
| --- | --- | --- |
| Age of Empires | LAN | — |
| Age of Empires II: Definitive Edition | LAN | [813780](https://store.steampowered.com/app/813780/) |
| Age of Empires II: HD Edition | In game | [221380](https://store.steampowered.com/app/221380/) |
| Age of Empires III (2005) | LAN | [105450](https://store.steampowered.com/app/105450/) |
| Age of Empires III: Definitive Edition | LAN | [933110](https://store.steampowered.com/app/933110/) |
| Age of Empires III: The Asian Dynasties | LAN | — |
| Age of Empires III: The WarChiefs | LAN | — |
| Age of Empires IV: Anniversary Edition | In game | [1466860](https://store.steampowered.com/app/1466860/) |
| Age of Empires Online | Original service closed | — |
| Age of Empires: Definitive Edition | LAN | [1017900](https://store.steampowered.com/app/1017900/) |
| Age of Empires: The Rise of Rome | LAN | — |
| Age of Mythology | LAN | — |
| Age of Mythology: Extended Edition | In game | [266840](https://store.steampowered.com/app/266840/) |
| Age of Mythology: Retold | In game | [1934680](https://store.steampowered.com/app/1934680/) |
| Age of Mythology: The Titans | LAN | — |
| Carmageddon | LAN | [282010](https://store.steampowered.com/app/282010/) |
| Carmageddon II: Carpocalypse Now | LAN | [282030](https://store.steampowered.com/app/282030/) |
| Carmageddon TDR 2000 | In game | [331650](https://store.steampowered.com/app/331650/) |
| Carmageddon: Max Damage | In game | [505170](https://store.steampowered.com/app/505170/) |
| Carmageddon: Reincarnation | LAN | — |
| Crysis 2 | Original service closed | [108800](https://store.steampowered.com/app/108800/) |
| Crysis 3 | Original service closed | [1282690](https://store.steampowered.com/app/1282690/) |
| Far Cry 2 | Original service closed | [19900](https://store.steampowered.com/app/19900/) |
| Far Cry 3 | Original service closed | [220240](https://store.steampowered.com/app/220240/) |
| Far Cry 4 | In game | [298110](https://store.steampowered.com/app/298110/) |
| Far Cry 5 | In game | [552520](https://store.steampowered.com/app/552520/) |
| Far Cry 6 | In game | [2369390](https://store.steampowered.com/app/2369390/) |
| Far Cry New Dawn | In game | [939960](https://store.steampowered.com/app/939960/) |
| Need for Speed (2015) | In game | [1262540](https://store.steampowered.com/app/1262540/) |
| Need for Speed Heat | In game | [1222680](https://store.steampowered.com/app/1222680/) |
| Need for Speed II | LAN | — |
| Need for Speed II: Special Edition | LAN | — |
| Need for Speed III: Hot Pursuit | LAN | — |
| Need for Speed Payback | In game | [1262580](https://store.steampowered.com/app/1262580/) |
| Need for Speed Unbound | In game | [1846380](https://store.steampowered.com/app/1846380/) |
| Need for Speed: Carbon | Original service closed | — |
| Need for Speed: High Stakes | LAN | — |
| Need for Speed: Hot Pursuit (2010) | In game | [47870](https://store.steampowered.com/app/47870/) |
| Need for Speed: Hot Pursuit 2 | LAN | — |
| Need for Speed: Hot Pursuit Remastered | In game | [1328660](https://store.steampowered.com/app/1328660/) |
| Need for Speed: Most Wanted (2005) | LAN | — |
| Need for Speed: Most Wanted (2012) | In game | [1262560](https://store.steampowered.com/app/1262560/) |
| Need for Speed: Porsche Unleashed | LAN | — |
| Need for Speed: ProStreet | LAN | — |
| Need for Speed: Rivals | Original service closed | [1262600](https://store.steampowered.com/app/1262600/) |
| Need for Speed: Shift | LAN | [24870](https://store.steampowered.com/app/24870/) |
| Need for Speed: The Run | Original service closed | — |
| Need for Speed: Undercover | Original service closed | [17430](https://store.steampowered.com/app/17430/) |
| Need for Speed: Underground | Original service closed | — |
| Need for Speed: Underground 2 | LAN | — |
| Red Faction Guerrilla Re-Mars-tered | In game | [667720](https://store.steampowered.com/app/667720/) |
| Red Faction Guerrilla Steam Edition | In game | [20500](https://store.steampowered.com/app/20500/) |
| Red Faction: Armageddon | In game | [55110](https://store.steampowered.com/app/55110/) |
| Shift 2: Unleashed | Original service closed | [47920](https://store.steampowered.com/app/47920/) |
| The Need for Speed (PC) | In game | — |
| The Need for Speed: Special Edition | LAN | — |

## Edition notes and sources

Sources reviewed December 17, 2026, in addition to the publisher listings
linked above.

- **Age of Empires and Age of Mythology.** [GameRanger](https://www.gameranger.com/games/pc/)
  documents the classic games and expansions. [Microsoft](https://support.ageofempires.com/hc/en-us/articles/31707207512084-Age-of-Empires-III-2007-Multiplayer-Services-Shut-Down)
  describes the closure of the original Age III online service. For Age of
  Empires Online, see [Project Celeste](https://www.projectceleste.com/).
  The original Age II and The Conquerors already have separate DirectPlay entries.
- **Carmageddon.** See the network modes for [the original game](https://strategywiki.org/wiki/Carmageddon/Network_Game)
  and [Carpocalypse Now](https://strategywiki.org/wiki/Carmageddon_II%3A_Carpocalypse_Now/Network_Game),
  and the [Reincarnation manual, page 38](https://steamcdn-a.akamaihd.net/steam/apps/249380/manuals/Carmageddon_Reincarnation_Manual_v3.pdf#page=38).
- **Crysis and Far Cry.** See the PC service history for [Crysis 2](https://www.pcgamingwiki.com/wiki/Crysis_2)
  and [Crysis 3](https://www.pcgamingwiki.com/wiki/Crysis_3). Ubisoft documents
  the loss of online features in [Far Cry 2](https://www.ubisoft.com/en-us/games/far-cry-2)
  and [Far Cry 3](https://store.ubisoft.com/eu/far-cry-3/640b1277bd130f46ab62f84d.html?lang=en-DK).
  The original Far Cry keeps its existing directory and server queries.
- **Need for Speed.** The early PC games have different network modes. See
  [Special Edition](https://www.pcgamingwiki.com/wiki/NFS%3A_SE), [II](https://www.pcgamingwiki.com/wiki/NFS2),
  [III manual](https://www.bestoldgames.net/download/games/need-for-speed-3-hot-pursuit/need-for-speed-3-hot-pursuit-manual.pdf#page=22),
  [High Stakes](https://www.cgwmuseum.org/galleries/issues/cgw_183.pdf#page=147),
  [Porsche Unleashed](https://www.pcgamingwiki.com/wiki/NFS%3A_Porsche_Unleashed)
  and [Hot Pursuit 2](https://www.pcgamingwiki.com/wiki/Need_for_Speed%3A_Hot_Pursuit_II).
  [Underground](https://www.pcgamingwiki.com/wiki/Need_for_Speed%3A_Underground)
  originally used online play. [Underground 2](https://www.pcgamingwiki.com/wiki/Nfsu2)
  and [Most Wanted (2005)](https://www.pcgamingwiki.com/wiki/NFS_Most_Wanted)
  support LAN. Check the patches for [ProStreet](https://www.nfsplanet.com/nfsps_patch_v1.1.php?lang=eng)
  and [Shift](https://www.shacknews.com/article/60557/need-for-speed-shift-patch).
  See EA's [older game shutdown announcement](https://forums.ea.com/discussions/need-for-speed-franchise-discussion-en/an-announcement-about-some-older-nfs-titles-/9487315/)
  and [Rivals notice](https://www.ea.com/games/need-for-speed/need-for-speed-rivals).
- **Red Faction.** The Windows edition of [Red Faction II](https://www.redfactionwiki.com/wiki/Red_Faction_II)
  offers bot matches and is excluded. Guerrilla Steam Edition and Re-Mars-tered
  have separate entries from the older OnLive listing.

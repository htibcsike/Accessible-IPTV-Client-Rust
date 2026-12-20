<!--
Az Accessible IPTV Client felhasználói útmutatója, magyarul. Ez a fordítás
az angol referenciafájl alapján készült.

Megjegyzések a fordítóknak:
- Más nyelvű fordításhoz másolja ezt a fájlt a docs/help/<nyelvi kód>.md
  útvonalra (például hu.md néven), majd fordítsa le a szöveget. A program a
  kezelőfelület nyelvéhez tartozó útmutatót jeleníti meg; ha ilyen fájl nem
  érhető el, az angol változatot használja.
- Minden {#topic-id} azonosítót pontosan, változtatás nélkül meg kell őrizni.
  A környezetérzékeny F1-súgó ezek alapján nyitja meg a megfelelő szakaszt.
  Csak az azonosító előtti címszöveget fordítsa le.
- A még le nem fordított szakasz elhagyható. Ha a felhasználó a program
  megfelelő részén F1-et nyom, az adott témakör angol szövege jelenik meg.
- A menüpontok és gombok elnevezése egyezzen meg a lefordított kezelőfelület
  szóhasználatával, hogy a felhasználó könnyen megtalálja a leírt elemeket.
- Az összetartozó sorok tetszés szerint tördelhetők. Az üres sor új bekezdést
  kezd, a „- ” karakterekkel induló sorok pedig felsorolási pontok.
-->

# Az Accessible IPTV Client felhasználói útmutatója {#user-guide}

Az Accessible IPTV Client az IPTV-szolgáltatók által kínált élő televízió- és rádióadások, valamint igény szerinti videótartalmak lejátszására szolgál. Kifejezetten billentyűzettel és képernyőolvasóval történő használatra készült. Együttműködik többek között az NVDA, a JAWS, a Narrátor és az Orca képernyőolvasókkal; emellett a különösen nagy lejátszási listákat és műsorújságokat is hatékonyan kezeli.

Ez az útmutató a program kezelését és a jelenlegi verzió fontosabb funkcióit ismerteti. Az F1 billentyű megnyomásakor a súgó közvetlenül az éppen használt kezelőelemhez, párbeszédablakhoz vagy funkcióhoz tartozó szakaszt nyitja meg, amennyiben ahhoz külön témakör készült.

## Az útmutató használata {#using-help}

Az útmutató ablakában a Tab billentyűvel lépkedhet az alábbi kezelőelemek között:

- Tartalomjegyzék (Témakörök): a súgó fejezeteinek és szakaszainak listája. A fel- és lefelé mutató nyílbillentyűkkel válasszon témakört; a szövegkurzor a hozzá tartozó szakasz elejére kerül, miközben a fókusz a listán marad. Az Enter billentyűvel vagy dupla kattintással léphet át a szövegmezőbe. Ha visszatér a tartalomjegyzékre, a program az éppen olvasott szakaszt jelöli ki, a szövegkurzor helyzetét változatlanul hagyva.
- Az útmutató szövege: a teljes súgó egyetlen, csak olvasható dokumentumban. A szövegmező az ablak nagyobb részét foglalja el; a benne megjelenő sorok a rendelkezésre álló szélességhez igazodnak. A tartalom a nyílbillentyűkkel vagy a képernyőolvasó folyamatos felolvasási parancsával olvasható; a szöveg más dokumentumokhoz hasonlóan kijelölhető és másolható.
- Keresés az útmutatóban: írjon be egy szót vagy kifejezést a keresőmezőbe. A Ctrl+F billentyűkombináció a mezőre helyezi a fókuszt, és kijelöli annak korábbi tartalmát.
- Következő találat: a gomb aktiválásával vagy a keresőmezőben az Enter megnyomásával a program az aktuális szövegpozíciótól előrefelé haladva keresi az első egyezést. A kis- és nagybetűk közötti különbséget figyelmen kívül hagyja. Találat esetén a megfelelő szövegrészt kijelöli, és a fókuszt az útmutató szövegére helyezi.
- Bezárás: elrejti az útmutató ablakát.

Az útmutató ablakát az Escape billentyűvel is bezárhatja. Megnyitáskor a program közli az útmutató nyelvét és a szakaszok számát, kereséskor pedig a találatról vagy annak hiányáról tájékoztat.

Az F3 billentyűvel a következő, a Shift+F3 billentyűkombinációval az előző találatra ugorhat. Ha nincs több találat az adott irányban, a program a dokumentum másik végéről folytatja a keresést. Az útmutató ablakában az F1 megnyomásával Az útmutató használata című szakaszhoz térhet vissza.

A súgóablakon kívül az F1 környezetérzékeny súgót nyit meg: ha a kezelőelemhez vagy funkcióhoz külön témakör tartozik, annak szövege jelenik meg. Ha az adott témakör hiányzik a fordításból, az angol útmutató megfelelő szakasza nyílik meg. Ha ott sincs ilyen témakör, a program a kiválasztott nyelvű súgó elejére lép. A Súgó > Felhasználói útmutató menüpont a főablakban utoljára meghatározott súgótémát nyitja meg. Ha újból megnyitja a dokumentumot egy adott témakörhöz, a program arra a szakaszra ugrik; az előző olvasási pozíció megőrzése ilyenkor nem garantált.

A súgó a program része, ezért internetkapcsolat nélkül is használható. Ha az aktuális felületi nyelvhez rendelkezésre áll fordítás, a program azon a nyelven jeleníti meg az útmutatót; ellenkező esetben az angol változatot használja.

## Első lépések {#getting-started}

1. Nyissa meg a Fájl > Lejátszási lista kezelése (Ctrl+M) ablakot, majd adja hozzá a szolgáltatója által biztosított forrást: egy számítógépen tárolt M3U-fájlt, egy internetes M3U-lejátszási lista címét vagy egy Xtream Codes-, illetve Stalker Portal-fiókot. Ezután nyomja meg az OK gombot. A csatornák betöltése a háttérben történik.
2. Ha a szolgáltató műsorújságot (EPG-t) is biztosít, az ahhoz tartozó forrást vegye fel a Fájl > Műsorújság kezelése (Ctrl+E) ablakban. Xtream Codes-fiók használatakor ezt a program automatikusan is elvégezheti.
3. A műsorújság-források automatikusan betöltődnek a háttérben. Ha egy helyi XMLTV-fájlt szeretne kézzel importálni, válassza a Fájl > Műsorújság importálása az adatbázisba (Ctrl+I) parancsot, majd jelölje ki a fájlt. A folyamat befejezéséről a program értesíti.
4. Válasszon kategóriát, jelölje ki a kívánt csatornát, majd a lejátszás megkezdéséhez nyomja meg az Enter billentyűt.

A program a munkamenetek között is megőrzi a lejátszási listákat, a műsorújság-forrásokat és a beállításokat, ezért ezeket rendszerint csak egyszer kell megadnia.

## A főablak {#main-window}

A főablakban böngészhet a csatornák között és elindíthatja a lejátszást. A Tab billentyűvel az alábbi sorrendben haladhat a kezelőelemek között, a Shift+Tab billentyűkombinációval pedig visszafelé lépkedhet:

1. Lejátszási lista nézete: meghatározza, mely források tartalma jelenjen meg.
2. Kategóriák: a csatornacsoportok listája.
3. Csatornák keresése: a csatornalista szűrésére szolgáló mező.
4. Csatornák: a kiválasztott kategória csatornái vagy a keresés eredményei.
5. Epizódleírás: a kijelölt csatorna aktuális és következő műsorának adatai, műsorújság-találat esetén pedig az adott műsor leírása.
6. Az adás URL-címe: a kijelölt csatorna internetes lejátszási címe. Ez a mező csak akkor jelenik meg, ha a Beállítások > Az adás URL-címének megjelenítése lehetőség engedélyezve van.

Az utolsó kezelőelemnél a Tab megnyomásával visszatérhet az elsőhöz.

Linuxon is a főablak menüsorában érhetők el az útmutatóban említett menük. A menüsor megnyitásának módja az asztali környezettől függhet.

### Lejátszási lista nézete {#playlist-view}

Ha több forrást is beállított, a Lejátszási lista nézete mezőben meghatározhatja a megjelenítendő kategóriák és csatornák körét. Választhatja az Összes lejátszási lista lehetőséget, vagy kijelölhet egyetlen listát. A program megjegyzi a választását.

### Kategóriák {#categories}

A Kategóriák listája a lejátszási listák csatornacsoportjait sorolja fel. Első két eleme az Összes csatorna és a Kedvencek; az utóbbi akkor is elérhető, ha még nincs benne csatorna. Az Összes lejátszási lista lehetőség választásakor a források külön ágakban szerepelnek. Egyes kategóriáknál a hozzájuk tartozó csatornák száma is megjelenik.

- A fel- és lefelé mutató nyílbillentyűkkel lépkedhet a kategóriák között. Amikor másik kategóriát jelöl ki, a program automatikusan frissíti a csatornalistát.
- Ha olyan összefogó ágat jelöl ki, amelyhez nem tartozik önálló kategória, a csatornalista változatlan marad.
- A Tab billentyűvel a Csatornák keresése mezőre, majd annak elhagyásával a csatornalistára léphet.
- A balra mutató nyílbillentyű összecsukja, a jobbra mutató pedig kibontja az alcsoportokat tartalmazó kategóriákat.

### Keresés {#search}

A Csatornák keresése mezőbe írt szöveggel szűrheti a csatornalistát. A szűrés alkalmazásához és a továbblépéshez nyomja meg az Enter vagy a Tab billentyűt. Amikor a fókusz a keresőmezőre kerül, a program kijelöli annak teljes tartalmát, így gépeléssel közvetlenül felülírhatja. Az Összes csatorna kategóriában a csatornalistát műsorújság-találatok is kiegészíthetik. Ennek feltétele, hogy a műsorújság használata engedélyezve legyen, a műsoradatok rendelkezésre álljanak, és ne legyen folyamatban importálás. A keresőkifejezésnek a kezdő és záró szóközök nélkül legalább 3 karakterből kell állnia, a csatornatalálatok száma pedig legfeljebb 75 lehet. Ilyenkor a program az egyező csatornanevekhez tartozó aktuális és későbbi műsorokból legfeljebb 100 találatot jeleníthet meg. A főablak keresőmezője nem műsorcím szerinti keresésre szolgál. Az éppen adásban lévő műsorok címére a Most adásban ablakban, szélesebb műsorkínálatban pedig a Nézet > Mentett műsorkeresések… lehetőséggel kereshet. A teljes kategória újbóli megjelenítéséhez törölje a keresőmező tartalmát, majd nyomja meg az Enter billentyűt.

### A csatornalista {#channel-list}

A csatornalista a kiválasztott kategória csatornáit vagy a keresés találatait jeleníti meg.

- Az Enter a kijelölt csatorna adásának lejátszását indítja el. Műsorújság-találat esetén a kiválasztott műsor sugárzási ideje határozza meg a műveletet: a jelenlegi vagy későbbi műsornál a program az élő adás megnyitását kezdeményezi; ha az adás időközben véget ért, az archívumból próbálja lejátszani.
- Az Alkalmazásgomb, a Shift+F10 vagy a jobb egérgombbal végzett kattintás megnyitja a csatorna helyi menüjét. Innen érhető el a Lejátszás, a Hozzáadás a kedvencekhez vagy az Eltávolítás a kedvencekből, a Felvétel vagy a Rögzítés leállítása, az Értesítés kérése műsorkezdés előtt…, a Felvétel ütemezése…, a Műsorújság megtekintése… és a Műsorarchívum… parancs. A Műsorarchívum… helyi menüparancs ebben a Rust-verzióban nem nyitja meg a korábbi műsorok listáját. A lista tényleges megnyitási módját a Műsorarchívum című rész ismerteti.
- A Ctrl+D hozzáadja a kijelölt csatornát a kedvencekhez, illetve eltávolítja onnan. A kijelölt csatorna kedvencjelölését a Delete billentyűvel is megszüntetheti, az aktuális kategóriától függetlenül. Ettől maga a csatorna nem törlődik.
- A Ctrl+Shift+R megkezdi a kijelölt csatorna adásának rögzítését; ismételt megnyomása leállítja azt.
- A Ctrl+G megnyomása után csatornaszámot adhat meg a kívánt adás elindításához. A Ctrl+0 az előző csatornára vált, a Ctrl+H pedig megnyitja a Legutóbb lejátszott csatornák listáját.
- A Ctrl+Shift+I a fókusz áthelyezése nélkül bemondja az aktuális csatorna nevét, a jelenlegi és a következő műsor címét, kezdési és befejezési idejét, valamint a rögzítés állapotát.

A kedvencként megjelölt csatornákat a Kedvencek kategóriában külön is elérheti. Ha a műsorújság megfelelő adatokat tartalmaz, a csatornanevet az aktuális és a következő műsor adatai egészíthetik ki. A kereséshez hozzáfűzött műsorújság-találatok külön sorokban a csatorna nevét, a műsor címét, továbbá kezdési és befejezési időpontját tüntetik fel.

### Epizódleírás és az adás URL-címe {#episode-description}

A csatornalistából a Tab billentyűvel az Epizódleírás mezőre léphet. Egy csatorna kijelölésekor itt olvasható az aktuális és a következő műsor címe, kezdési és befejezési időpontja, valamint leírása, amennyiben ezek az adatok rendelkezésre állnak. Műsorújság-találat kijelölésekor a mező az adott műsor leírását tartalmazza. A Shift+Tab billentyűkombinációval közvetlenül visszatérhet a csatornalistára. A mező tartalma a kijelöléssel együtt automatikusan frissül.

Ha engedélyezte a Beállítások > Az adás URL-címének megjelenítése lehetőséget, az Epizódleírás után a Tab ismételt megnyomásával az „Az adás URL-címe” mezőre léphet. Itt a csatorna internetes lejátszási címe olvasható, amely például hibajelentés készítésekor lehet hasznos. A legtöbb felhasználónak nincs szüksége e mező állandó megjelenítésére. Az URL-cím hozzáférési adatokat is tartalmazhat, ezért hibajelentésben csak ezek eltávolítása után ossza meg.

## Kedvencek {#favorites}

A Kedvencek segítségével a leggyakrabban használt csatornákat egy helyen érheti el. Egy csatorna hozzáadásához nyomja meg a Ctrl+D billentyűkombinációt, használja a helyi menü megfelelő parancsát, vagy válassza a Nézet > Hozzáadás a kedvencekhez lehetőséget. A kedvencként megjelölt csatornák a kategórialista elején található Kedvencek csoportba kerülnek; a Nézet > Ugrás a kedvencekhez paranccsal közvetlenül megnyithatja ezt a kategóriát.

Egy kedvenc eltávolításához jelölje ki a csatornát, majd nyomja meg ismét a Ctrl+D billentyűkombinációt, vagy használja a Delete billentyűt.

A program a kedvenceket a csatorna adatai, valamint – ha rendelkezésre áll – a szolgáltatói forrás azonosítója alapján tartja nyilván. Ha egy egyszerű M3U-listában a csatornákhoz csak megjelenített név tartozik, az azonos nevűeket a program közös kedvencként kezelheti. A csatorna az adás internetes címének frissítése után is a kedvencek között marad, ha az azonosításához használt adatok változatlanok. E nyilvántartás nem tárolja az adás URL-címét vagy a fiók jelszavát.

A Nézet > Legutóbb lejátszott csatornák… menüpont a korábban hallgatott vagy nézett adók listáját nyitja meg. A Nézet > Előző csatorna (Ctrl+0) paranccsal visszatérhet ahhoz, amelyet közvetlenül a jelenlegi előtt választott.

## Igény szerinti videó {#video-on-demand}

A Nézet > Igény szerinti videó (filmek és sorozatok) paranccsal külön ablakban nyithatja meg a szolgáltató film- és sorozatkínálatát. Az „Igény szerinti videók csoportjai” listában a kategóriák, az „Igény szerinti videók elemei” listában a hozzájuk tartozó tartalmak jelennek meg. A „Keresés az igény szerinti videók között” mezőbe írt kifejezéssel az Enter megnyomásakor szűrheti a kínálatot. A csoportnevek a Filmek vagy Sorozatok megjelöléssel kezdődnek, amelyet a szolgáltatói kategória neve követ. Sorozat kiválasztásakor a részek évadonként, az epizódszámok sorrendjében jelennek meg.

A film vagy epizód lejátszásához jelölje ki a kívánt tételt, majd nyomja meg az Enter billentyűt, vagy használja a Lejátszás / megnyitás gombot, amelyhez a program a képernyőolvasók számára az „A kijelölt elem lejátszása vagy megnyitása” nevet adja meg. A tartalom adatait az „A kijelölt elem részletei” mezőben olvashatja el. A Vissza gomb az előző listát nyitja meg.

A Nézet > Élő TV és műsorarchívum paranccsal visszatérhet az élő csatornákhoz. Az igény szerinti videók ablakát az Escape billentyűvel is bezárhatja. A szűrés megszüntetéséhez ürítse ki a keresőmezőt, majd nyomja meg az Enter billentyűt.

Az igény szerinti videók Xtream Codes-fiókkal érhetők el a legmegbízhatóbban, mivel ez a fióktípus pontos információkat biztosít a szolgáltató kínálatáról. Egyszerű M3U-lejátszási listák esetén a program a csoportnevek és az epizódszámozás alapján ismeri fel a filmeket és a sorozatokat.

A beépített lejátszó Lejátszás > Előző epizód (Ctrl+PageUp) és Következő epizód (Ctrl+PageDown) parancsaival kézzel válthat az aktuális sorozat részei között. A billentyűkombinációk módosíthatók. Amíg a program a szomszédos epizódot keresi, folytatódik az aktuális rész lejátszása; elérhetetlenség vagy bizonytalan egyezés esetén nem történik váltás. Másik tartalom elindítása vagy a lejátszási lista megváltozása érvényteleníti a korábbi keresést.

A Lejátszó > A következő epizód automatikus lejátszása beállítás alapértelmezés szerint ki van kapcsolva. Ha engedélyezi, egy sorozatepizód szabályos befejezésekor a program tíz másodperces visszaszámlálást indít a következő, egyértelműen azonosított rész lejátszása előtt. A Lejátszás most gombbal azonnal elindíthatja azt; a Mégse gombbal vagy az Escape billentyűvel megszakíthatja az automatikus folytatást. A visszaszámlálás nem indul el, ha kézzel leállítja a lejátszást, vagy az epizód hiba miatt idő előtt megszakad. Más tartalom elindításakor vagy a lejátszási lista változásakor a korábbi folytatási művelet érvényét veszti. Ha a következő epizód nem azonosítható egyértelműen, a lejátszás befejeződik.

Igény szerinti videók lejátszásakor a Ctrl+Bal és a Ctrl+Jobb 10 másodperces, a Ctrl+Shift+Bal és a Ctrl+Shift+Jobb 60 másodperces vissza-, illetve előreugrásra szolgál. A Ctrl+T megnyitja az Ugrás lejátszási pozícióra… ablakot; a T billentyűvel bemondathatja az eltelt, a teljes és a hátralévő időt. A billentyűparancsok módosíthatók. A lejátszás közbeni ugrást a beépített MPV-motor jelenleg nem támogatja. A kiválasztott forrásnak és a lejátszónak lehetővé kell tennie a pozíció módosítását, és ismertnek kell lennie a tartalom időtartamának. Ezek a parancsok az élő adások lejátszását nem változtatják meg.

### Folytatásra váró tartalmak {#continue-watching}

A beépített lejátszó megjegyzi a videótárból elindított filmek és sorozatepizódok lejátszási pozícióját. Ha van érvényes mentés, a tartalom következő megnyitásakor három lehetőség közül választhat. A Folytatás a mentett lejátszási pozíciótól indítja el a tartalmat. A Lejátszás az elejétől törli a folytatási pontot, és újrakezdi a műsort. A Mégse megőrzi a mentést, és nem szakítja meg az éppen folyó lejátszást. Az Escape és az ablak bezárása szintén megszakítja a műveletet. Az első 30 másodpercben, illetve a befejezés közelében nem készül folytatási pont. A program legfeljebb 200 tételt őriz meg; a folytatáshoz a forrásnak és a beépített lejátszónak támogatnia kell a mentett kezdőpozíció alkalmazását. Külső lejátszókra és archív műsorokra ez a lehetőség nem terjed ki.

A Nézet > Folytatásra váró tartalmak… ablakban a mentett bejegyzéseket a legutóbbitól a legrégebbi felé haladva tekintheti át, a főablakban választott lejátszási listától függetlenül. Minden sor feltünteti a címet, a lejátszási pozíciót, a legutóbbi lejátszás időpontját (helyi idő szerint) és az elérhetőség ellenőrzésének eredményét. Korábbi mentésnél előfordulhat, hogy a cím még nem áll rendelkezésre. A Folytatás gombbal vagy az Enter billentyűvel kezdeményezheti a kijelölt tartalom ellenőrzését. Ha az ellenőrzés egyértelmű egyezést talál, a program felajánlja a mentett pozíciótól vagy az elejétől történő lejátszást, illetve a művelet megszakítását. Az Elérhetőség ellenőrzése ugyanazt a vizsgálatot lejátszás nélkül végzi el. A hálózati műveletek a háttérben futnak; az ablak közben bezárható. Az ellenőrzés önmagában nem indít lejátszási adatfolyamot.

Az Elérhető állapot azt jelenti, hogy a tartalom egyértelműen azonosítható az aktuális kínálatban; a tényleges lejátszás sikerét nem garantálja. A Nem érhető el vagy nem azonosítható egyértelműen jelzés eltávolított tételre, hiányzó fiókra vagy bizonytalan egyezésre is utalhat. Hálózati hiba esetén külön üzenet jelzi, hogy az ellenőrzés nem sikerült; ez önmagában nem bizonyítja, hogy a tartalom már nem érhető el. A program egyik esetben sem törli automatikusan a mentett pozíciót. Ha a lejátszási listák az ellenőrzés közben megváltoztak, nyissa meg újra az ablakot. Folytatáshoz válassza a beépített lejátszót, és szakítsa meg az esetleges átküldést.

A Mentett pozíció törlése gombbal vagy a Delete billentyűvel egyetlen bejegyzést távolíthat el; az Összes mentett pozíció törlése gombbal pedig egyszerre valamennyit. Mindkét művelet megerősítést kér, és kizárólag a folytatási adatokat érinti: a szolgáltatói tartalmakat és a felvett fájlokat nem törli. Ha az érintett tartalom lejátszása éppen folyamatban van, a program az adott lejátszási munkamenetben már nem hoz létre új folytatási pontot. A pozíció mentése csak a tartalom következő elindításától folytatódik.

Xtream Codes-fióknál a program a szolgáltató film- vagy epizódazonosítóját a beállított fiókhoz és a tartalom típusához kapcsolja; sorozatnál annak azonosítóját is figyelembe veszi. Így a lejátszási URL-cím változása önmagában nem akadályozza az új rendszerben mentett pozíció visszakeresését. Azonos cím alapján nem társít eltérő tartalmakat. A szolgáltatói azonosító lecserélése vagy újrafelhasználása, illetve a fiók eltávolítása és újbóli felvétele továbbra is befolyásolhatja az egyezést. Egyszerű M3U-listánál megbízható tartalomazonosító hiányában a program a pontos URL-címre és – ha rendelkezésre áll – a forrás azonosítójára támaszkodik; megváltozott URL-címhez nem rendeli hozzá találomra a korábbi mentést.

A régi, kizárólag URL-alapú mentések megmaradnak. Xtream-tartalom ismételt megnyitásakor a pontos korábbi egyezés alapján az új azonosítóhoz rendelhetők; megváltozott URL-cím alapján ez nem végezhető el biztonságosan. A korábban forráshoz nem kapcsolt M3U-mentést a program nem rendeli önkényesen valamelyik listához. Előfordulhat, hogy a korábbi folytatási pont eléréséhez az epizódot az eredeti sorozatból kell megnyitnia: az alkalmazás nem tölti le minden sorozat összes epizódját pusztán a mentés megkereséséhez. A tárolt előzmények a címet, az időadatokat és a visszakereséshez feltétlenül szükséges azonosítókat foglalják magukban; az adások URL-címeit és a bejelentkezési adatokat nem tartalmazzák. A beállítások titkosított exportja a folytatási előzményeket is tartalmazza.

A Folytatásra váró tartalmak ablak Típus mezőjében az Igény szerinti videó és a Felvételek között választhat. A program a helyi felvételek folytatási pozícióit külön tárolja. Ellenőrzéskor a háttérben, kizárólag a beállított felvételi mappákban keres; az elérési útnak és a fájl tárolt jellemzőinek egyaránt egyezniük kell. Hiányzó vagy időközben lecserélt fájl esetén nem indul el a lejátszás. Az egyenkénti és az összes bejegyzésre kiterjedő törlés mindig csak a kiválasztott típusra vonatkozik.

## Lejátszási lista kezelése {#playlist-manager}

A Fájl > Lejátszási lista kezelése (Ctrl+M) ablakban a beállított források jelennek meg. Megnyitásakor a fókusz ezek listájára kerül.

- Fájl hozzáadása: a számítógépen tárolt M3U- vagy M3U8-formátumú lejátszási lista felvétele.
- URL-cím hozzáadása: egy internetes M3U-lejátszási lista címének megadása.
- Xtream Codes hozzáadása: fiók beállítása.
- Stalker Portal hozzáadása: MAG-portálfiók felvétele.

Jelölje ki a kívánt forrást, majd használja az URL-cím másolása, az Átnevezés vagy az Eltávolítás gombot. Az F2 billentyűvel szintén átnevezheti, a Delete billentyűvel pedig megerősítés után eltávolíthatja a kijelölt bejegyzést. A forráshoz megadott név kizárólag azonosításra szolgáló címke; magát a forrást nem módosítja. Az URL-cím másolása gomb internetes lejátszási listánál a teljes forráscímet, szolgáltatói fióknál a kiszolgáló alapcímét helyezi a vágólapra. A másolt cím hozzáférési adatokat is tartalmazhat; ne ossza meg ezeket illetéktelenekkel. A Szerkesztés gombbal a kijelölt forrás beállításait módosíthatja.

A Frissítés gombbal vagy az F5 billentyűvel kezdeményezheti a kijelölt forrás újbóli betöltését. A program előbb menti a kezelőablakban végzett módosításokat; az állapotjelzések tájékoztatnak a műveletről. Valamennyi forrás frissítéséhez a listában nyomja meg a Ctrl+A billentyűkombinációt, majd az F5 billentyűt. Ha közben másik sorra lép, a program ismét csak a kijelölt forrást tekinti a frissítés célpontjának. Az alkalmazás indításkor, majd háromóránként automatikusan is frissíti a lejátszási listákat.

A módosítások mentéséhez nyomja meg az OK gombot, a még nem mentett változtatások elvetéséhez pedig a Mégse gombot. Az OK megnyomása után a csatornák újratöltődnek. A Mégse azonban nem vonja vissza a Frissítés gombbal vagy az F5 billentyűvel már mentett módosításokat.

Az Xtream Codes- és Stalker Portal-fiókok lejátszási listáinak háttértáron mentett másolatát a program hat órán át frissnek tekinti, így például az újraindításkor gyorsabban töltheti be az adatokat. A határidőn túli betöltéskor vagy kézi frissítéskor ismét megkísérli lekérni a szolgáltató kínálatát. Ha a lekérés sikertelen, és rendelkezésre áll mentett másolat, azt használja akár hat óránál régebbi adatokkal is; erről az állapotsorban tájékoztat.

### Xtream Codes-fiókok {#xtream-codes}

Xtream Codes-fiók beállításához a szolgáltatótól kapott kiszolgálócímre, felhasználónévre és jelszóra van szükség. A Név mezőbe tetszőleges megnevezést írhat, amely a fiók azonosítását segíti. Ha bejelölve hagyja az XMLTV-forrás URL-címének automatikus hozzáadása jelölőnégyzetet, a program a szolgáltató műsorújság-forrását is felveszi a Műsorújság kezelése ablakba.

Az Xtream Codes-fiókok ezenfelül hozzáférést biztosíthatnak igény szerinti videókhoz és – ha a szolgáltató támogatja – műsorarchívumhoz. A fiók állapota a Fájl > Fiókadatok menüpontban tekinthető meg.

### Stalker Portal-fiókok {#stalker-portal}

Stalker Portal-fiók beállításához meg kell adni a portál címét, valamint a szolgáltatónál regisztrált MAC-címet. Egyes portálok felhasználónevet és jelszót is kérnek. A Véletlenszerű MAC-cím generálása lehetőség új címet hoz létre; ezt csak akkor használja, ha a szolgáltató kifejezetten arra kéri, hogy Ön válasszon MAC-címet. Ha bejelöli az „A szolgáltató XMLTV-forrásának automatikus hozzáadása, ha elérhető” jelölőnégyzetet, a program megpróbálja felvenni a portál műsorújság-forrását.

## Műsorújság (EPG) {#epg}

A műsorújság, más néven EPG, megmutatja, hogy az egyes csatornákon éppen melyik műsor van adásban, és mi következik utána. Az adatok a szolgáltató vagy más forrás által közzétett XMLTV-fájlokból származnak. A program ezeket egy helyi adatbázisba importálja, majd többek között az Epizódleírás mezőben, a Most adásban és a Műsorújság megtekintése… ablakban, továbbá a műsorarchívum listáiban és a keresések során használja fel.

### Műsorújság kezelése {#epg-manager}

A Fájl > Műsorújság kezelése (Ctrl+E) ablakban a beállított műsorújság-források jelennek meg.

- Fájl hozzáadása: a számítógépen tárolt XMLTV-fájl (.xml vagy .xml.gz) felvétele.
- URL-cím hozzáadása: internetes XMLTV-műsorújság címének megadása.

Az alapértelmezés szerint bejelölt „Az egyes lejátszási listákban megadott műsorújság használata is” lehetőség engedélyezi a forrásokhoz tartozó adásrendek automatikus importálását. Számos lista az első sorában hivatkozik erre az adatforrásra; a program a kézzel felvett műsorújságokat is betölti, az azonos forrásokat azonban csak egyszer dolgozza fel.

Jelölje ki a kívánt forrást, majd használja az URL-cím másolása, az Átnevezés vagy az Eltávolítás gombot. Átnevezéshez az F2, eltávolításhoz a Delete billentyűt is használhatja. Az URL-cím másolása gomb az internetes forrásoknál használható. A vágólapra a teljes cím kerül akkor is, ha a listában a program elfedi annak egyes bizalmas adatait. Megosztás előtt távolítsa el a hozzáférési adatokat. A módosítások mentéséhez nyomja meg az OK gombot.

### A műsorújság importálása {#import-epg}

A Fájl > Műsorújság importálása az adatbázisba (Ctrl+I) paranccsal válasszon ki egy helyi XMLTV-fájlt (.xml vagy .xml.gz). A program felveszi a fájlt a műsorújság-források közé, majd betölti annak adatait a helyi adatbázisba, a többi forrásból származó műsoradatokat változatlanul hagyva. A művelet a háttérben fut, így közben folytathatja a lejátszást vagy a böngészést. A program értesíti az importálás befejezéséről. Nagy méretű műsorújságok feldolgozása több percig is tarthat.

Ha több forrás közül csak némelyiket sikerül importálni, az erről szóló üzenet közli a betöltött források számát. Sikertelen feldolgozás esetén a program nem írja felül az érintett forrás korábban tárolt adatait a hiányosan beolvasottakkal. A régebbi adatok azonban már elavultak lehetnek.

A program időnként automatikusan, külön értesítés nélkül is frissíti a műsorújságot. A csatornákat a műsorújság-azonosító és a csatornanév alapján társítja az adatokhoz; a névegyeztetés az ország- és minőségjelölések szokásos eltéréseit is figyelembe veszi.

Ha egy importált műsorújság adatai nem jelennek meg valamely csatornánál, ellenőrizze, hogy a beállított forrás valóban tartalmazza-e az adott csatornát, majd frissítse a műsorújság adatait; helyi XMLTV-fájl esetén ismételje meg a kézi importálást. A program részletes naplót készít a folyamatról; ezzel kapcsolatban lásd a Hibaelhárítás című részt.

### Most adásban {#whats-on-now}

A Fájl > Most adásban (Ctrl+W) ablak felsorolja, hogy melyik műsor van éppen adásban azokon a csatornákon, amelyekhez a műsorújság megfelelő adatai rendelkezésre állnak. A sorok formátuma: csatornanév – műsorcím (kezdési és befejezési időpont helyi idő szerint).

- A lista sorai között a fel- és lefelé mutató nyílbillentyűkkel lépkedhet.
- A Műsorok szűrése mezőben a műsorcím vagy a csatornanév egy részének megadásával szűkítheti a listát. A találatok gépelés közben frissülnek; a mezőben az Enter megnyomásával a fókusz a listára kerül.
- Jelölje ki a kívánt műsort, majd a Lejátszás gombbal indítsa el a hozzá tartozó csatorna adását.
- A Felvétel ütemezése gombbal beállíthatja a kijelölt műsor rögzítését.
- Az Escape bezárja az ablakot.

A Fájl > Műsorújság időpont szerint… ablakban adja meg a kívánt helyi dátumot és időpontot, majd válasszon az Összes csatorna és a Kedvencek lehetőség között. Az elnevezett kedvenclisták kiválasztását ez az ablak jelenleg még nem támogatja. A Műsorok megjelenítése gombbal megnyithatja az adott időpont műsorkínálatát. Minden sor feltünteti a csatorna nevét, a műsor címét, valamint a kezdési és befejezési időpontot. A Felvétel ütemezése gombbal rögzítést állíthat be, az Értesítés kérése műsorkezdés előtt… gombbal pedig még el nem kezdődött műsorhoz értesítést kérhet. Az Exportálás naptárba… gombbal naptárfájlt készíthet a kijelölt műsor adataiból. A Műsoradatok… gombbal elolvashatja a leírást, továbbá az epizód címét és számát, ha ezek szerepelnek a műsorújságban. A Műsoradatok ablakból az Escape billentyűvel térhet vissza a kijelölt sorhoz.

### Csatorna műsorújsága (Műsorújság megtekintése) {#channel-epg}

A Műsorújság megtekintése… parancs a csatorna helyi menüjében érhető el. A megnyíló ablak időrendben sorolja fel az aktuális adást és a következő hét napban kezdődő műsorokat, amennyiben adataik szerepelnek a műsorújságban.

- A Tab billentyűvel a kijelölt műsor leírását tartalmazó mező és az ablak műveleti gombjai is elérhetők.
- A műsor kijelölése után a Felvétel ütemezése gombbal időzítheti a rögzítést. Az Értesítés beállítása gombbal egy még el nem kezdődött adáshoz kérhet figyelmeztetést.
- Az Escape bezárja az ablakot.

### Értesítések műsorkezdés előtt {#reminders}

Még el nem kezdődött műsorhoz a csatorna műsorújságában az Értesítés beállítása gombbal, a Műsorújság időpont szerint ablakban az Értesítés kérése műsorkezdés előtt… gombbal, illetve a főablakban egy műsorújság-keresési találat helyi menüjében az utóbbi paranccsal kérhet figyelmeztetést. Ha a főablakban közvetlenül egy csatorna helyi menüjéből kezdeményezi ezt a műveletet, először annak műsorújsága nyílik meg, ahol kiválaszthatja a kívánt műsort. A Most adásban ablakban ez a funkció nem érhető el. Az értesítést a műsor kezdete előtt 0–120 perccel kérheti; alapértéke 5 perc. A 0 azt jelenti, hogy a program a kezdéskor értesít. A Mégse nem hoz létre új beállítást. Ha ugyanahhoz a csatornához és kezdési időponthoz ismét értesítést kér, a mentett fájlban a legutóbb megadott beállítás marad meg.

A Felvételek > Értesítések műsorkezdés előtt… ablakban áttekintheti a műsorok kezdési időpontját, az előzetes értesítés időzítését és az egyes bejegyzések állapotát. A kijelölt, még el nem kezdődött műsornál az Értesítés beállítása gombbal vagy az Enter billentyűvel módosíthatja a figyelmeztetés időzítését. A Törlés gombbal vagy a Delete billentyűvel egyetlen bejegyzést távolíthat el; az Összes értesítés törlése gombbal pedig valamennyit. Mindkét művelet megerősítést kér. A Frissítés gomb újra megjeleníti az aktuális adatokat. Legfeljebb 500 bejegyzés tárolható; a korábbi értesítések nem szorítják ki azokat, amelyek megjelenítése még esedékes. A törlés sem a felvételeket, sem azok ütemezését nem módosítja.

Amikor esedékessé válik az értesítés, a program párbeszédablakban közli a műsor címét, a csatorna nevét, továbbá az adás kezdetének dátumát és időpontját helyi idő szerint. A Csatorna megnyitása gombbal indíthatja el az adást; a Bezárás gomb és az Escape billentyű nem változtatja meg az éppen folyó lejátszást. A program mindig az aktuális lejátszási listából próbálja egyértelműen azonosítani a csatornát, nem egy korábban mentett URL-címet használ. Amíg másik párbeszédablak van nyitva, a program nem jelenít meg új figyelmeztetést; erre annak bezárása után kerülhet sor, amennyiben a műsor még nem ért véget.

A beállított értesítések a program újraindítása után is megmaradnak, megjelenítésükhöz azonban az alkalmazásnak futnia kell. A funkció a rendszertálcára minimalizált alkalmazásban is működik, de nem indítja el önállóan a bezárt programot, és nem ébreszti fel az alvó számítógépet. Újraindításkor vagy az alvó állapotból való visszatéréskor a már elkezdődött, de még folyamatban lévő műsorról is megjelenhet a korábban elmaradt figyelmeztetés; a befejeződött adásokhoz tartozó bejegyzések lejárnak. Az alkalmazás a teljes kilépés előtt figyelmeztet, ha még vannak értesítésre váró műsorok. Frissítéskor vagy a rendszer által kikényszerített bezárás esetén ez a figyelmeztetés elmaradhat.

A műsorkezdési értesítés nem ütemez felvételt. Rögzítéshez használja a műsorújság ablakában a **Felvétel ütemezése** gombot, vagy a főablak megfelelő találatának helyi menüjében az azonos nevű parancsot. A program az értesítéseket külön fájlba menti, lejátszási URL-címek és jelszavak nélkül. A **Beállítások exportálása…** paranccsal készített teljes, titkosított biztonsági mentés az értesítéseket is tartalmazza. Ha a program a jelzés megjelenítése és az állapot mentése között leáll, újraindításkor ugyanarról a műsorról ismét értesítheti.

A megjelenő figyelmeztetésnél az Újabb értesítés 5 perc múlva gombbal elhalaszthatja a jelzést. Ha a műsor még nem kezdődött el, az Értesítés a műsor kezdetekor lehetőséget is választhatja. Az elhalasztott értesítés időpontjának meg kell előznie a műsor végét. Az új időpont a program újraindítása után is megmarad.

A Műsorújság időpont szerint ablakban a kiválasztott műsorhoz, illetve az értesítések ablakában a kijelölt bejegyzéshez az Exportálás naptárba… paranccsal ICS-formátumú naptárfájlt készíthet. A fájl a műsor címét, a csatorna nevét, továbbá a kezdési és befejezési időpontot koordinált világidő (UTC) szerint tartalmazza; a naptárprogram a saját időzónájában jelenítheti meg az időpontokat. Az exportálás nem ütemez felvételt, nem indít lejátszást, és nem ébreszti fel a számítógépet.

Az **Értesítések műsorkezdés előtt** ablakban az **Időpontváltozások áttekintése…** gombbal összehasonlíthatja a korábban mentett adásidőt a friss műsorújság adataival. A listában a műsorcím és a csatornanév mellett a régi és az új kezdési, illetve befejezési időpont is szerepel. Bizonytalan egyezésre a program külön figyelmeztet. Ilyenkor ellenőrizze, hogy ugyanarról az adásról van-e szó. Válassza ki a kívánt időpontváltozást, majd erősítse meg a módosítást.

A program alapértelmezés szerint az eredetileg megadott számú perccel az új kezdési időpont előtt értesíti. Ha korábban elhalasztotta a jelzést, eldöntheti, hogy annak időpontja ugyanannyi idővel tolódjon el, mint a műsor kezdete, vagy az eredeti értesítési beállítás lépjen újra érvénybe. A **Jelzés a műsorújság frissítése után, ha megváltozott egy értesítésre kijelölt műsor adásideje** jelölőnégyzettel külön figyelmeztetést is kérhet. Az értesítés időpontja ekkor is csak jóváhagyás után módosul.

### Műsorújság hozzárendelése egy csatornához {#assign-programme-guide}

Előfordulhat, hogy a program nem a megfelelő műsorújság-adatokat társítja egy csatornához, vagy egyáltalán nem talál egyezést. Jelölje ki az érintett élő csatornát, majd válassza a Nézet > Műsorújság hozzárendelése… lehetőséget. A megnyíló ablakban válassza ki a korábban kijelölt csatorna műsorújságban szereplő megfelelőjét, majd erősítse meg döntését. A program megjegyzi a hozzárendelést, és minden későbbi műsoradat-lekérdezéskor figyelembe veszi. Az automatikus párosítás visszaállításához ugyanebben az ablakban válassza az Automatikus párosítás használata lehetőséget.

## Műsorarchívum {#catch-up}

Az archívumot biztosító csatornákon a korábban sugárzott műsorok utólag is lejátszhatók. A műsorok listájának megnyitásához válassza a csatorna helyi menüjében a Műsorújság megtekintése… parancsot, majd az ott megjelenő Műsorarchívum… gombot. Az ablak dátummal és időponttal együtt sorolja fel az elérhető archív műsorokat. A csatorna helyi menüjében található, azonos nevű Műsorarchívum… parancs viszont ebben a Rust-verzióban az éppen adásban lévő műsor lejátszását kezdeményezi, ha rendelkezésre állnak annak műsorújság-adatai; nem a korábbi műsorok listáját nyitja meg.

- A fel- és lefelé mutató nyílbillentyűkkel mozoghat a műsorok között.
- Az Enter lejátssza a kijelölt műsort.
- Az Alkalmazásgomb vagy a Shift+F10 megnyitja a helyi menüt. A Lejátszás paranccsal elindíthatja a kijelölt műsort, a Letöltés lehetőséggel pedig fájlba mentheti. Mindkét művelet külön gombbal is elérhető.
- A Tab billentyűvel a kijelölt műsor leírását tartalmazó mező, valamint a Lejátszás, a Letöltés és a Bezárás gomb is elérhető.
- Az Escape bezárja az ablakot.

Ha egy archív műsor lejátszása után bezárja a beépített lejátszót, a program visszatér a műsorarchívum listájához, és a kijelölés az imént lejátszott műsoron marad.

Szolgáltatónként eltér, mennyi ideig érhetők el a korábbi műsorok; rendszerint az elmúlt néhány nap adásai játszhatók le.

### Archív műsorok letöltése {#catch-up-downloads}

A Letöltés parancs az archív műsort a letöltési mappába menti; ennek beállításáról a Felvételek című részben olvashat. A fájlnév a csatorna nevét és a műsor eredeti sugárzási időpontját tartalmazza. Minden letöltéshez külön ablak tartozik, amely egyetlen, csak olvasható mezőben jelzi az előrehaladást, az eltelt és a becsült hátralévő időt, valamint az addig letöltött adatmennyiséget.

- Az Escape megnyomásával vagy a Bezárás paranccsal csak elrejti az ablakot; maga a folyamat tovább fut.
- A Nézet > Letöltések megjelenítése (Ctrl+Shift+D) paranccsal ismét előhívhatja a letöltési ablakokat.
- A letöltést a Mégse gombbal, majd a művelet megerősítésével szakíthatja meg. Később nem folytatható.

Ha a letöltés nem sikerül, az ablak jelzi a hiba okát. Átmeneti probléma esetén a program néhányszor automatikusan újra megkísérli a letöltést. Sok szolgáltató fiókonként egyszerre csak egy adatfolyamot engedélyez. Ha a szolgáltató megtagadja a letöltést, ellenőrizze, hogy ugyanahhoz a fiókhoz tartozó lejátszás, rögzítés vagy másik letöltés foglalja-e a kapcsolatot. A többi adatfolyam befejeződése vagy leállítása után próbálja meg újra.

## Beépített lejátszó {#built-in-player}

A beépített lejátszó külső program nélkül játssza le az adásokat. Ablaka akkor nyílik meg, amikor elindít egy csatornát, kivéve, ha a Beállítások > Lejátszó megjelenítése az Enter lenyomására lehetőség ki van kapcsolva. Utóbbi esetben a lejátszás elindul, de az ablak nem jelenik meg.

A lejátszó vezérlőelemei közé tartozik az Ugrás a lejátszásban csúszka, a Lejátszási pozíció és az Aktuális felirat jelzése, a Hangerő csúszka, a Hangsáv kiválasztása mező, valamint a Szüneteltetés vagy folytatás, a Leállítás, a Felvétel, az Átküldés, a Teljes képernyős nézet be- és kikapcsolása és a Felirat betöltése gomb. A lejátszási pozíció módosítása csak az azt támogató tartalomnál és lejátszómotornál használható.

A lejátszó fontosabb billentyűparancsai:

- Szóköz: aktiválja a fókuszban lévő gombot; például a Szüneteltetés vagy folytatás gombon a két lejátszási állapot között vált.
- Ctrl+P: lejátszás vagy szüneteltetés.
- Ctrl+S: a lejátszás leállítása és a lejátszóablak elrejtése.
- Ctrl+R: az éppen hallgatott vagy nézett adás rögzítésének elindítása, illetve leállítása.
- Fel és Le nyílbillentyű: a hangerő módosítása 2 százalékpontos lépésekben.
- Ctrl+Fel és Ctrl+Le: a hangerő módosítása 5 százalékpontos lépésekben.
- A: a következő hangsáv kiválasztása.
- S: váltás a feliratsávok között. A Kikapcsolva lehetőséggel letilthatja a feliratok megjelenítését. Feliratsávot a Lejátszás > Feliratok menüben választhat VLC- vagy MPV-motor használatakor; külső állomány megnyitására a Feliratfájl betöltése… parancs szolgál.
- Shift+S: a feliratok automatikus felolvasásának be- vagy kikapcsolása.
- C: az aktuális felirat felolvasása; ennek hiányában a legutóbbi bejegyzés ismételt meghallgatása.
- Page Up és Page Down: lépkedés a már megjelent feliratok között visszafelé, illetve előre a legutóbbi bejegyzésig.
- I: az aktuális csatorna nevének, a jelenlegi és a következő műsor címének, kezdési és befejezési idejének, valamint a rögzítés állapotának bemondása.
- D: a hangkimeneti eszköz kiválasztása (csak VLC-motorral).
- Ctrl+C: az adás átküldése másik eszközre.
- F11: a teljes képernyős nézet be- vagy kikapcsolása. Az Escape billentyűvel térhet vissza az ablakos nézethez.
- Ctrl+W: elrejti a lejátszóablakot; a lejátszás folytatódik.
- Ctrl+Q: leállítja a lejátszást, és elrejti a lejátszóablakot.

A lejátszási műveletek a Lejátszás menüben is elérhetők. Ha egy élő adás megszakad, a lejátszó automatikusan megkísérli az újracsatlakozást, és lehetőség szerint ismét a korábban kiválasztott hangsávot állítja be.

A Lejátszás > Elalvásidőzítő… paranccsal beállíthatja, hogy a beépített médialejátszó 1–1440 perc múlva leállítsa a műsor lejátszását. Az időzítést 0 megadásával kapcsolhatja ki. A következő ablakban a leállítást megelőző fokozatos halkítás időtartamát adhatja meg másodpercben. Alapértéke 5 másodperc; 0 esetén a hangerő változatlan marad. Legfeljebb 300 másodperces halkítás állítható be, amely nem lehet hosszabb a teljes visszaszámlálásnál. A Mégse bármelyik ablakban megőrzi a korábbi időzítést.

A fokozatos halkítás kizárólag a beépített lejátszó műsorhangját érinti; a képernyőolvasó, a feliratfelolvasás és a külső lejátszók hangereje, valamint a felvételek tartalma nem változik. Ha közben módosítja a hangerőt, a program az új értéket veszi alapul. Az időzítés törlésekor és a következő lejátszás indításakor a korábban beállított hangerő áll vissza. A visszaszámlálás csatornaváltás, újracsatlakozás és a helyben tárolt adáson belüli ugrás után is folytatódik; a kézi leállítás vagy a lejátszóablak bezárása megszünteti. Ha csak elrejti a lejátszóablakot, az időzítés továbbra is érvényben marad. Az időzítő lejártakor a már folyamatban lévő felvételek nem szakadnak meg, és a számítógép bekapcsolva marad. A halkítás beállított időtartamát a program megjegyzi, az aktív visszaszámlálás azonban újraindítás után nem folytatódik.

A Lejátszás > Élő adás helyi tárolása… paranccsal ideiglenesen megőrizheti az élő műsor már beérkezett részét. A funkció kezdetben ki van kapcsolva. Engedélyezésekor 1–30 perces megőrzési idő és adatforrásonként 64–4096 MiB-os tárhelykorlát adható meg; az alapérték 10 perc és 512 MiB. Az időtartam értékeként megadott 0 kikapcsolja a helyi tárolást. Bármelyik határ elérésekor a legrégebbi részletek törlődnek. Ha folyamatban lévő felvételek miatt több adatforrás marad aktív, azok tárhelyigénye összeadódik; ehhez a fájlrendszer járulékos helyfoglalása is hozzájárul. A megőrzött előzmény az alkalmazás bezárása után nem érhető el.

A Lejátszás > Élő adás visszatekerése… paranccsal másodpercben adhatja meg, mennyivel korábbi részhez kíván visszatérni. A tényleges ugrási pontot az adás kulcsképei határozzák meg, ezért az eltérhet a kért időponttól. A Visszatérés az élő adáshoz paranccsal a legutóbb teljes egészében beérkezett részlethez ugorhat; az így elérhető műsorrész néhány másodperccel elmaradhat a szolgáltató élő adásától. A visszatekerés nem változtatja meg a lejátszási sebességet, és nem nyit új szolgáltatói kapcsolatot. Hosszabb szüneteltetéskor a korábbi pozíció kikerülhet a megőrzött időszakból; ekkor a műsor a még elérhető legrégebbi részlettől folytatódik, amiről állapotüzenet tájékoztat.

A helyi tárolás a beépített lejátszóval megnyitott élő adásokhoz használható; külső lejátszókra és távoli eszközökre nem terjed ki. Hálózati kimaradás vagy lassú háttértár mellett továbbra is előfordulhat várakozás. Egyes források, például különálló hang- vagy feliratsávot használó HLS-adások, nem alakíthatók át a szükséges helyi formátumra a sávok megőrzésével. Ha az indítás meghiúsul, kapcsolja ki a tárolást, majd kísérelje meg a közvetlen lejátszást.

Ebben az üzemmódban külső feliratfájl nem tölthető be, mert időzítése nem rendelhető megbízhatóan az élő adáshoz. A támogatott, adásba ágyazott feliratok időzítése igazodik a műsorhoz. Visszatekeréskor a korábbi feliratfelolvasási munkamenet megszűnik, így az előző lejátszási pozícióhoz tartozó felirat nem hangzik el az új időpontban. A helyi tárolás önmagában nem teszi lehetővé az egyébként nem támogatott élő feliratok felismerését vagy felolvasását.

Ha engedélyezte az élő adás helyi tárolását, a Lejátszás > Az elmúlt percek mentése… paranccsal új MPEG-TS-fájlba mentheti a műsor utolsó néhány másodpercét vagy percét. Adja meg az időtartamot és a fájl nevét. A program kizárólag teljes egészében beérkezett szakaszokat használ, ezért a mentett részlet a kért időpontnál valamivel korábban kezdődhet. A Mégse megszakítja az exportálást; a meglévő fájlok érintetlenül maradnak.

A Némítás be- és kikapcsolása paranccsal elnémíthatja a beépített lejátszót vagy visszakapcsolhatja annak hangját anélkül, hogy szüneteltetné a lejátszást vagy a rögzítést. Az alapértelmezett billentyűparancs a főablakban Ctrl+Shift+M, a lejátszóban M; mindkettő módosítható. A némítás csatornaváltás és újracsatlakozás után is aktív marad. A Lejátszó > Hangerő megjegyzése csatornánként lehetőség alapértelmezés szerint ki van kapcsolva. Engedélyezésekor a program minden csatornához külön megjegyzi a beállított hangerőt, a lejátszási listát vagy a szolgáltatót is figyelembe véve. Mentett érték hiányában az általános lejátszóhangerőt használja. Egyik funkció sem módosítja a képernyőolvasó hangerejét.

Igény szerinti videóban vagy helyi felvételben a Lejátszás > Könyvjelző hozzáadása… paranccsal névvel jelölheti meg az aktuális lejátszási pozíciót, amennyiben a lejátszó és a tartalom támogatja az időpontra ugrást, valamint ismert a teljes időtartam. A Könyvjelzők… ablakban az adott tartalomhoz mentett bejegyzéseket találja. Az Enter billentyűvel vagy az Ugrás a könyvjelzőhöz gombbal a kívánt pozícióra ugorhat; az Átnevezés és a Törlés a kijelölt könyvjelzőre vonatkozik. Egyazon tartalomhoz különböző nevű könyvjelzőket adhat meg; összesen legfeljebb 1000 bejegyzés tárolható. Ezek függetlenek az automatikusan mentett lejátszási pozíciótól.

### Hangsávok {#audio-tracks}

VLC- vagy MPV-motor használatakor a csatornához tartozó hangsávok közül kiválaszthatja például a kívánt nyelvű kísérőhangot vagy az audionarrációt. Az A billentyű a következő hangsávra vált; ugyanezt a Lejátszás > Hangsáv menüből is megteheti. A Tab billentyűvel elérhető Hangsáv kiválasztása mezőben a kijelölt sáv nevét olvashatja el.

A program megjegyzi a sikeresen végrehajtott kézi hangsávválasztást, és ugyanannál a csatornánál a következő lejátszáskor megpróbálja automatikusan alkalmazni. MPV használatakor a program csak akkor tekinti sikeresnek a váltást, ha a lejátszómotor visszaigazolja. Ha a motor elutasítja a kézi sávváltást, az „A hangsáv nem érhető el” állapotjelzést kapja. Az automatikus választási lehetőségekről az Előnyben részesített hangsáv című részben olvashat.

### Feliratfelolvasás {#subtitle-speech}

Helyi MKV-felvétel lejátszásakor a Lejátszás > Beágyazott feliratsáv felolvasása… paranccsal választhatja ki a kívánt nyelvű és típusú szöveges sávot. Ha a Feliratok felolvasása beállítás engedélyezve van, a szöveg a felvétellel időben összehangolva hangzik el. Az aktuális és a korábban megjelent feliratok ismét meghallgathatók. A képalapú feliratsávokat külön jelzés azonosítja a listában. Másik feliratforrás kiválasztása vagy a lejátszás leállítása megszünteti az adott sáv felolvasását.

Ha az adás támogatott formátumú feliratot tartalmaz, az a képen jelenhet meg. VLC- vagy MPV-motor használatakor a Lejátszás > Feliratok menüben kiválaszthatja a rendelkezésre álló beágyazott sávokat, illetve a Kikapcsolva lehetőséget. MPV használatakor csak a motor által visszaigazolt választás minősül sikeresnek. Külső állomány megnyitására a Lejátszás > Feliratfájl betöltése… parancs szolgál. A képen történő megjelenítéshez a program jelenleg csak a VLC-motorhoz csatolja a kiválasztott fájlt; a támogatott szövegfájlok feldolgozása külön művelet. A Lejátszás > Feliratok felolvasása (Shift+S) bekapcsolásával a betöltött SRT-, ASS-, SSA- vagy WebVTT-fájl feliratai a megfelelő időpontban hangzanak el, akkor is, ha a lejátszóablakot elrejti. Az éppen megjelenített szöveg a lejátszó vezérlőpaneljén az Aktuális felirat nevű jelzésnél is olvasható. A beépített lejátszó az élő adásba ágyazott feliratokat jelenleg nem olvassa fel. Az ASS/SSA-fájlok feldolgozásakor a párbeszédek szövege hangzik el; a formázási utasítások és a vektoros rajzelemek kimaradnak.

A Beállítások > Feliratfelolvasás almenüben kiválaszthatja, hogy a képernyőolvasó vagy az alkalmazás saját beszédhangja szólaltassa meg a szöveget. Utóbbi kizárólag Windows rendszeren, SAPI-támogatással használható. A felolvasási sebességet a Beállítások > Feliratfelolvasás > Az alkalmazás felolvasási sebessége… paranccsal módosíthatja. A −10 és +10 közötti skálán a 0 az alapérték. Ez a beállítás sem a műsor lejátszási sebességét, sem a képernyőolvasó beszédsebességét nem befolyásolja.

Az alkalmazás felolvasási hangerejét és kimeneti eszközét ugyanitt, a médialejátszó beállításaitól függetlenül módosíthatja. A program egy próbamondatot olvas fel; ezután megerősítheti a választását. Elutasítás esetén az előző beállítás marad érvényben. Vezetékes vagy Bluetooth-fejhallgatót, illetve külön hangkártyát akkor választhat, ha azt a rendszer az alkalmazás beszédhangjához elérhető kimenetként felsorolja.

Az eszköz elérhetetlenné válásakor a felolvasás alapértelmezés szerint a kapcsolat helyreállásáig szünetel. Külön engedélyezheti a rendszer alapértelmezett kimenetére történő átváltást. Ezek a beállítások az alkalmazás beszédhangjára vonatkoznak; a képernyőolvasó hangerejét és kimenetét annak saját beállításaiban módosíthatja.

A Lejátszás > Aktuális felirat felolvasása (C) paranccsal az adott lejátszási pozícióhoz tartozó szöveget hallgathatja meg; ha ilyenkor nincs felirat, a legutóbbi bejegyzés hangzik el. Az Előző felirat (Page Up) és a Következő felirat (Page Down) segítségével a feliratok előzményeiben lépkedhet, így meghallgathatja azokat a szövegrészeket, amelyekről lemaradt. Ezekkel a léptetőparancsokkal a lejátszás aktuális időpontját követő feliratok nem érhetők el. A parancsok az automatikus felolvasás kikapcsolt állapotában is használhatók.

A főablak Beállítások > Feliratfelolvasás almenüjéből szintén elérhető az aktuális és az előző bejegyzés meghallgatása, valamint a Legutóbbi feliratok áttekintése… ablak.

A külső MPV-lejátszó szöveges feliratai az alkalmazás által indított és felügyelt munkamenetben olvashatók fel; az önállóan elindított példányokra ez nem vonatkozik. A képként tárolt feliratok szövegfelismerése nem támogatott. Más külső lejátszóknál a feliratok képi megjelenítése önmagában nem biztosít felolvasási lehetőséget.

A Beállítások > Feliratfelolvasás > Feliratkezelési lehetőségek… ablakban ellenőrizheti, hogy az egyes lejátszók támogatják-e a szöveges feliratok felolvasását. Az „elérhető”, „ez a lejátszó nem támogatja” és „még nincs ellenőrizve” állapotok eltérő jelentésűek; az utóbbi nem tekinthető a működés igazolásának.

A Lejátszás > Felirat időzítése… (Ctrl+Shift+T) ablakban VLC- vagy MPV-motor használatakor ezredmásodpercben adhatja meg a kívánt eltolást, legfeljebb tíz percnyi előrehozással vagy késleltetéssel. A léptetőmezőben az érték 500 ezredmásodperces lépésekben módosítható; pozitív értéknél mind a képi megjelenítés, mind a fájlból betöltött szöveg felolvasása későbbre tolódik. Az Időzítés alaphelyzetbe állítása gomb hatására az eltolás megszűnik; a Mégse megőrzi a korábbi értéket. Új tartalom indításakor az igazítás alaphelyzetbe kerül. A beállítás a műsor lejátszási sebességét és a képernyőolvasó beszédtempóját sem befolyásolja.

Ha a megnyitott helyi felvételben tetszőleges lejátszási pozícióra ugorhat, a betöltött felirat teljes szövegében kereshet. A **Lejátszás** menü **Feliratfájl betöltése…** parancsával nyisson meg egy külső feliratfájlt, vagy – ha a felvétel tartalmaz szöveges feliratsávot – válassza ki azt a **Beágyazott feliratsáv felolvasása…** paranccsal. Ugyanebben a menüben válassza a **Keresés a felvétel feliratában…** parancsot, és írja be a keresett szót vagy kifejezést. A találati lista minden sora a feliratrész eredeti időpontját és szövegét tartalmazza. Pontosan egy találat kijelölése után az Enter billentyűvel vagy az **Ugrás lejátszási pozícióra…** gombbal a feliratrész elejére ugorhat. Ha módosította a felirat időzítését, a lejátszó az ugrásnál ezt is figyelembe veszi.

Helyi felvétel lejátszásakor a **Lejátszás** menü **Felirat mentése szövegfájlba…** parancsával TXT-formátumban mentheti a betöltött felirat teljes szövegét. Minden feliratrészlet előtt annak eredeti kezdési és befejezési időpontja szerepel, ezredmásodperces pontossággal. A felirat időzítésének módosítása a mentett időpontokat nem érinti. Ha csak a keresés egyes találataira van szüksége, jelölje ki őket, majd válassza a **Kijelölt találatok mentése…** gombot.

### Hangkimeneti eszköz {#audio-output-device}

A VLC-motort használó beépített lejátszóban a Lejátszás > Hangkimeneti eszköz… (D) paranccsal megadhatja, melyik hangszórón vagy fejhallgatón szóljon a műsorhang. Így például a műsor és a képernyőolvasó hangját eltérő kimenetre irányíthatja. A lista első eleme „A rendszer alapértelmezett eszköze”, amelyet az operációs rendszer határoz meg; ezt a libVLC által elérhetőként jelzett kimeneti eszközök követik. A program megjegyzi a választását, és minden új lejátszás kezdetekor alkalmazza. Az MPV-motor használatakor a parancs nem érhető el.

### Hangszínszabályozó {#equalizer}

A beépített lejátszó hangzását a Lejátszás > Hangszínszabályozó… paranccsal módosíthatja. A funkció alapértelmezés szerint ki van kapcsolva. A párbeszédablakban a Tab billentyűvel előre, a Shift+Tab billentyűkombinációval visszafelé haladhat a kezelőelemek között; az utolsó elemről ismét az elsőre, illetve az elsőről az utolsóra léphet.

- Hangszínszabályozó bekapcsolása: jelölőnégyzet a funkció be- és kikapcsolásához. A már beállított értékek kikapcsoláskor megmaradnak.
- Hangzásprofil: a következő tíz gyári beállítás közül választhat: Lineáris, Mély hangok kiemelése, Magas hangok kiemelése, Ének- és beszédhang kiemelése, Klasszikus, Rock, Pop, Dance, Lágy és Fejhallgató. Egy gyári profil kiválasztása automatikusan bekapcsolja a hangszínszabályozót. Az Egyéni jelzés akkor jelenik meg, ha az előerősítés és a sávok értékei egyik gyári beállítással sem egyeznek meg; ez nem külön választható hangzásgörbe.
- Előerősítés: a teljes hangjel erősítését vagy csillapítását módosító csúszka.
- A tíz frekvenciasáv csúszkái: 60 Hz, 170 Hz, 310 Hz, 600 Hz, 1 kHz, 3 kHz, 6 kHz, 12 kHz, 14 kHz és 16 kHz. A képernyőolvasó a sáv nevét és a beállított értéket is bemondja.
- Visszaállítás: az előerősítés és valamennyi frekvenciasáv értékét 0 dB-re állítja, a hangzásprofil ismét Lineáris lesz. A hangszínszabályozó be- vagy kikapcsolt állapota változatlan marad.

Valamennyi csúszka −20 és +20 decibel között szabályozható. A Fel és Jobb nyílbillentyű 1 decibellel növeli, a Le és Bal nyílbillentyű ugyanennyivel csökkenti a fókuszban lévő csúszka értékét. A Page Up és Page Down billentyűkkel 5 decibeles lépésekben növelheti, illetve csökkentheti az értéket, a Home a −20, az End pedig a +20 decibeles szélsőértékre állítja a csúszkát. A nagy erősítés torzítást okozhat; ilyen esetben csökkentse az előerősítést. Az értékek változtatása nem kapcsolja be automatikusan a kikapcsolt hangszínszabályozót. Ha az így módosított értékek egy gyári profillal egyeznek meg, annak neve jelenik meg ismét.

Aktív, támogatott VLC- vagy MPV-lejátszás esetén a bekapcsolt hangszínszabályozó beállításainak hatása azonnal hallható. Az OK gombbal mentheti a választását; a Mégse gombbal, az Escape billentyűvel vagy az ablak bezárásával visszaállíthatja a megnyitáskor érvényes beállításokat, az ideiglenes módosítások mentése nélkül. Sikeres mentés után a megadott értékek a későbbi lejátszáskor és az alkalmazás újraindítása után is rendelkezésre állnak.

A hangszínszabályozás mindkét beépített lejátszómotorral használható: a VLC saját hangszínszabályozójával és az MPV hangszűrőivel. A kikapcsolt, illetve mindenütt 0 dB-re állított hangszínszabályozó nem módosítja a hangjelet. A külső lejátszók hangzását ez a párbeszédablak nem szabályozza. Ha az egyszerű lejátszó működik, a libVLC nem támogatja a funkciót, vagy a lejátszómotor nem tudja alkalmazni a kiválasztott értékeket, a program erről állapotüzenetben tájékoztat. A beállításokat ekkor is elmentheti; azok egy támogatott lejátszómotor használatakor juthatnak érvényre. Ha az MPV nem tudja alkalmazni a hangszűrőket, a lejátszás ennek ellenére folytatódik.

### A lejátszó vezérlése a főablakból {#player-from-main-window}

A főablak Lejátszó menüjéből anélkül vezérelheti a beépített lejátszót, hogy annak ablakára kellene váltania:

- Beépített lejátszó megjelenítése: Ctrl+Shift+J.
- Lejátszás / szüneteltetés: Ctrl+Shift+P.
- Leállítás: Ctrl+Shift+S.
- Átküldés / kapcsolódás…: Ctrl+Shift+C.
- Ctrl+Fel és Ctrl+Le: a hangerő módosítása két százalékpontos lépésekben.

## Médialejátszó {#media-player}

A Beállítások > Használandó médialejátszó menüpont határozza meg, melyik program játssza le az adásokat. Választhatja a Beépített lejátszó lehetőséget vagy egy külső programot, például VLC-t, MPC-t, MPC-BE-t, MPV-t, PotPlayert, Kodit vagy SMPlayert. Az Egyéni lejátszó… lehetőséggel más program végrehajtható fájlját is megadhatja.

A Beállítások > Beépített lejátszómotor almenüben külön választhat a VLC (alapértelmezett) és az MPV (kísérleti) motor között. A változtatás a következő lejátszáskor lép életbe. Az MPV használatához a programcsomagtól függetlenül beszerzett, működő libmpv függvénytár szükséges. Ha nem elérhető, az alkalmazás jelzi a problémát, és nem vált át automatikusan másik motorra. Ilyenkor Ön választhatja ismét a VLC-motort. A kísérleti MPV-motor támogatja a hangsávok és a beágyazott feliratsávok kiválasztását, továbbá a felirat időzítésének módosítását. A lejátszás közbeni időpontra ugrás és a programon belüli hangkimenet-választás azonban jelenleg nem érhető el MPV-vel. A mentett kezdőpozíciót a motor a tartalom betöltésekor tudja alkalmazni. A többi funkció támogatása is függhet a választott motortól. A külső MPV-program kiválasztása nem azonos a beépített MPV-motor bekapcsolásával.

A rögzítés, az archív műsorok letöltése és az átküldés a kiválasztott médialejátszótól függetlenül ugyanúgy használható. Az ebben az útmutatóban ismertetett hangsávkezelési funkciók és lejátszóbillentyűk azonban kifejezetten a beépített lejátszóra vonatkoznak.

## Előnyben részesített hangsáv {#preferred-audio-track}

A Beállítások > Előnyben részesített hangsáv… menüpontban szabályozhatja, hogy a beépített lejátszó automatikusan melyik hangsávot használja.

- Az „Audionarrációs hangsáv előnyben részesítése, ha elérhető” lehetőség engedélyezésekor a csatornához megjegyzett sáv neve élvez elsőbbséget; ezt követik a funkcióra utaló többnyelvű elnevezések, például: audio description, AD, Audiodeskription és Hörfilm. Ha név alapján nem talál egyezést, a megjegyzett sávpozíciót veszi figyelembe, amennyiben az használható. Ha ez sem vezet eredményre, és több hangsáv érhető el, a program az utolsó sávot is kiválaszthatja. Ez önmagában nem igazolja, hogy a kiválasztott hangsáv valóban audionarrációt tartalmaz.
- A szövegmezőben vesszővel elválasztva adhat meg hangsávneveket vagy nyelveket, a kívánt sorrendben, a legfontosabbal kezdve; például: audio description, magyar. A program ezeket a kifejezéseket akkor veszi figyelembe, ha az audionarráció automatikus előnyben részesítése ki van kapcsolva. A mező üresen hagyása nem törli a korábban megjegyzett választásokat. Ha egyik szabály alapján sem jelöl ki másikat, a program megtartja a lejátszómotor alapértelmezett hangsávját.

A program megjegyzi a sikeresen végrehajtott kézi hangsávválasztást. Amikor újból megnyitja ugyanazt a csatornát, a program elsőként ezt a sávot próbálja beállítani. Ha az audionarráció előnyben részesítése ki van kapcsolva, a csatornához megjegyzett sáv után a legutóbbi kézi választást, végül a szövegmezőben megadott kifejezéseket veszi figyelembe. A beállítás a csatorna nevéhez kötődik; név hiányában a tvg-name, majd a tvg-id mező szolgál azonosításra. Így különböző lejátszási listák azonos nevű csatornáihoz közös hangsávbeállítás tartozhat.

A rögzítési formátumtól függ, hány hangsáv kerül a felvételbe. MKA-formátumban a program valamennyi hangsávot eredeti kódolással menti. A többi hangrögzítési formátumnál csak egy sávot tárol, a hangsávválasztási beállításokat figyelembe véve. Videofelvételnél minden hangsáv bekerül a fájlba; ha a választott sáv azonosítható, alapértelmezettként jelöli meg a program.

## Felvételek {#recordings}

Ha a helyi felvételben tetszőleges lejátszási pozícióra ugorhat, nyissa meg a beépített lejátszó **Lejátszás** menüjét, és válassza a **Felvétel lejátszási sebessége…** parancsot. A normál sebesség mellett lassított (0,75×) és gyorsított (1,25×, 1,5× vagy 2×) lejátszás is választható. Az eredeti sebesség visszaállításához használja a **Normál sebesség** parancsot.

A szolgáltatói és felvételi kapcsolati korlátokon belül akkor is rögzítheti egy csatorna adását, ha közben másik műsort hallgat vagy néz, illetve ha nincs folyamatban lejátszás.

- A Felvételek > Rögzítés indítása (Ctrl+Shift+R) paranccsal elindíthatja a főablakban kijelölt csatorna adásának rögzítését. A parancs ismételt használata leállítja a folyamatot.
- A csatorna helyi menüjében található Felvétel parancs ugyanezt teszi. A beépített lejátszó Felvétel parancsával (Ctrl+R) az éppen hallgatott vagy nézett adást rögzítheti.
- A Felvételek > Rögzítés leállítása paranccsal befejezheti a kijelölt csatornán folyó felvételt. Az Összes rögzítés leállítása valamennyi aktív felvételt befejezi.
- A Felvételek > Felvételek mappájának megnyitása paranccsal az aktuális mentési mappában található fájlokat érheti el.
- A Felvételek > Letöltési mappa beállítása… paranccsal választhatja ki ezt a mappát. Az archív műsorok letöltött fájljai is ide kerülnek.
- Minden rögzítéshez külön naplófájl készül a felvételek mappáján belüli logs alkönyvtárban. Ha a rögzítés figyelmeztetéssel vagy hibával fejeződik be, az értesítés összefoglalja a naplóban szereplő figyelmeztetéseket, hibákat és végzetes hibákat. A fájl végén a tervezett és a tényleges időtartam, valamint a figyelmeztetések és hibák típus szerinti összesítése olvasható, az előfordulásukra vonatkozó időadatokkal, ha azok rendelkezésre állnak. Az összefoglaló nem feltétlenül sorol fel minden hibatípust és időpontot; a részletes bejegyzéseket ugyanabban a naplófájlban találja.

Ha a beépített lejátszóban éppen megnyitott csatorna adását kezdi rögzíteni, a lejátszás és a rögzítés ugyanazt a szolgáltatói kapcsolatot használja. Emiatt a funkció olyan fiókokkal is működik, amelyek egyszerre csak egy adatfolyamot engedélyeznek.

A rögzítés leállításakor a program megkísérli a fájl szabályos lezárását. Ez a formátumtól és a fájl méretétől függően hosszabb ideig is eltarthat.

Ha az élő adás helyi tárolásának bekapcsolása után indítja el ugyanannak a forrásnak a rögzítését, a felvétel és a lejátszás közös bejövő adatfolyamot használhat. A mentés a legfrissebb elkészült részlettől kezdődik, nem attól a ponttól, ahová korábban visszatekert. A lejátszó leállítása nem szünteti meg a felvételhez szükséges forrást. Amíg a rögzítés a helyi tárolásra támaszkodik, annak kikapcsolását a program megakadályozza. Egyetlen adatfolyamot engedélyező előfizetésnél másik csatorna megnyitását a folyamatban lévő rögzítés továbbra is korlátozhatja.

A Felvételek > Felvételek tárhelyének ellenőrzése… paranccsal megvizsgálhatja a tényleges mentési mappa elérhetőségét és írhatóságát, valamint a hozzá tartozó meghajtó szabad tárhelyét. Az írási próba során a program ideiglenes fájlt hoz létre, majd eltávolítja azt; a meglévő felvételeket nem módosítja és nem törli. A kézzel kért vizsgálat a háttérben fut. A megjelenő eredmény a ténylegesen ellenőrzött mappát, a szabad helyet és az indításhoz előírt alsó határt tartalmazza.

A Felvételek > Minimális szabad tárhely… menüpontban 0–65536 MiB közötti értéket adhat meg; alapértelmezése 256 MiB. Ha a felvétel indításakor ennél kevesebb hely áll rendelkezésre, a rögzítés nem indul el. A 0 kizárólag a minimális szabad tárhelyre vonatkozó követelményt szünteti meg: a mappának továbbra is írhatónak kell lennie, és a szabad tárhelyet is meg kell tudni állapítani. A tárhely méretére vonatkozó feltétel akkor is teljesül, ha a szabad hely pontosan megegyezik a megadott értékkel.

A program a kézi és az ütemezett rögzítés megkezdésekor, illetve az archív műsorok rögzítőmotorral történő letöltésének indításakor is elvégzi az ellenőrzést. Nem az ütemezés beállításakor mért, esetleg már elavult adatokra támaszkodik. Hiba esetén az ütemezett felvétel sikertelen állapotba kerül; a hely felszabadítása után szükség lehet az ismételt ütemezésre. Más programok és a folyamatban lévő felvételek később is csökkenthetik a rendelkezésre álló helyet. A vizsgálat ezért nem garantálja a teljes műsor rögzíthetőségét, nem foglal le előre lemezterületet, és a felvétel közben önmagában nem biztosít állandó tárhelytartalékot. Elegendő kapacitásról továbbra is a felhasználónak kell gondoskodnia.

A Felvételek > Szabad tárhely figyelése… menüpontban a rögzítés közben öt másodpercenként végzett ellenőrzést szabályozhatja. Alapértelmezés szerint 1024 MiB alatti szabad tárhelynél figyelmeztet a program. A felvételek automatikus leállítása kezdetben ki van kapcsolva; engedélyezésekor a leállítás küszöbértéke alapértelmezésben 256 MiB. A figyelmeztetési küszöb nem lehet alacsonyabb a leállítási küszöbnél. Az ugyanarra a meghajtóra készülő felvételekről közös figyelmeztetést kap; automatikus leállítás esetén az összes érintett rögzítés szabályos lezárását kezdeményezi a program. Ez az ellenőrzés nem foglal le tárhelyet, és megtelt vagy leválasztott meghajtó esetén nem garantálja a fájl szabályos lezárását.

A Felvételek > Felvételtár… ablak legfeljebb 20 mappa lezárt felvételeit jeleníti meg; ezek közé a mindenkori felvételi mappa is beletartozik. A Mappa hozzáadása… paranccsal egy meglévő mappát vehet fel a listába, az új felvételek mentési helyét azonban ez nem módosítja. A Mappa eltávolítása a felvételtárból parancs a fájlokat érintetlenül hagyja. A mindenkori felvételi mappa nem távolítható el a listából.

Cím, csatorna vagy dátum alapján kereshet. A Lejátszás / folytatás megnyitja a kijelölt fájlt, és – ha van mentett lejátszási pozíció – felajánlja a folytatást. Az időtartamot és a felvétel állapotát a program a rendelkezésre álló adatok alapján jeleníti meg; régebbi fájloknál az Ismeretlen jelzés szerepelhet. A folyamatban lévő felvételek és a beépített lejátszóban éppen megnyitott fájlok nem kerülnek a listába. A Cím átnevezése… csak a megjelenített címet módosítja: a fájlnév, a folytatási pozíció és a könyvjelzők megmaradnak. A Frissítés gombbal ismét beolvashatja a felvételi mappák tartalmát.

Az Áthelyezés a felvételi lomtárba… parancs a fájlt az alkalmazás saját, az adott felvételi mappán belül kialakított lomtárába helyezi; ettől még nem szabadul fel tárhely. Ezeket a fájlokat a Törölt felvételek megjelenítése jelölőnégyzettel teheti láthatóvá. A Felvétel visszaállítása paranccsal az eredeti mappájába helyezheti a fájlt; a program nem ír felül azonos nevű állományt. Ebben a nézetben a Felvételfájl törlése… parancs megerősítés után végleg törli a kijelölt fájlt. Az Ütemezett felvételek listájából eltávolított bejegyzéshez tartozó médiafájl megmarad.

Az Összes felvételi mappa lehetőség a beállított mappák közös nézetét nyitja meg. Állapot szerint szűrhet, illetve dátum, cím, időtartam vagy fájlméret alapján rendezhet; a Csökkenő sorrend jelölőnégyzet megfordítja a rendezés irányát. A Ctrl+A valamennyi megjelenített sort kijelöli. Az állapotsor a kijelölt felvételek számát és összesített méretét is közli. A lomtárba helyezés, a végleges törlés és a visszaállítás több kijelölt fájlon is végrehajtható; lejátszáshoz és a cím módosításához egyetlen felvételt jelöljön ki. A beolvasás és a szűrés a háttérben fut. Az ablak bezárása a már jóváhagyott fájlműveletet nem szakítja meg.

A Felvételtárban a Lista exportálása CSV-fájlba… paranccsal az aktuális szűrésnek és rendezésnek megfelelően mentheti a felvételek címét, csatornáját, dátumát, időtartamát, állapotát és fájlméretét. Az exportált táblázat nem tartalmaz elérési utakat vagy lejátszási URL-címeket; a képletet jelölő karakterrel kezdődő szöveges adatokat a program védi a táblázatkezelő automatikus képletkiértékelésével szemben. A felvételtár megjegyzi a kiválasztott mappát, a keresőkifejezést, az állapotszűrőt és a rendezési beállításokat. A Törölt felvételek megjelenítése jelölőnégyzet az ablak újbóli megnyitásakor mindig kikapcsolt állapotban van. Az exportálás csak kérésre, a médiafájlok ismételt beolvasása nélkül történik.

A munkamenethez tartozó lejátszási sor összeállításához jelölje ki a kívánt felvételeket, majd válassza a Hozzáadás a lejátszási sorhoz parancsot. A Felvételek lejátszási sora… ablakban a Feljebb helyezés és a Lejjebb helyezés gombbal (Ctrl+Fel és Ctrl+Le) módosíthatja a sorrendet, az Eltávolítás a lejátszási sorból gombbal vagy a Delete billentyűvel pedig a kijelölt tételt veheti ki a listából. A sor lejátszása gomb aktiválásakor a lista első felvétele indul el. A Leállítás az aktuális felvétel végén paranccsal az éppen lejátszott elem után állíthatja le a folyamatot. A program minden fájlt akkor ellenőriz, amikor sorra kerül. Ha a fájl hiányzik, megváltozott, vagy a felvétel még folyamatban van, a sor lejátszása megáll, és a program megnevezi az érintett felvételt.

A **Felvételek lejátszási sora** ablakban a **Lejátszási sor mentése…** gombbal elnevezheti és a beállított sorrendben mentheti a lejátszásra váró felvételek listáját. Legfeljebb 30 mentett lejátszási sor tárolható, egyenként legfeljebb 500 felvétellel. Menteni, betölteni és törölni akkor lehet, amikor a sor lejátszása nincs folyamatban. A **Mentett lejátszási sor betöltése…** gombbal visszaállíthatja a korábbi összeállítást. Ha a jelenlegi sor nem üres, a program megerősítést kér annak lecserélése előtt. Az egyes fájlokat közvetlenül lejátszásuk előtt ellenőrzi. A **Mentett lejátszási sor törlése…** gomb kizárólag a mentett listát törli, a felvételfájlokat nem.

Ha a felvétel fejezetekre tagolódik, a Lejátszás > A felvétel fejezetei… ablakban azok nevét és kezdési időpontját tekintheti meg. Jelölje ki a kívánt fejezetet, és az Enter billentyűvel ugorjon annak elejére. A Felvételtárban jelölje ki a kívánt felvételt, majd válassza a Felvételi problémák időpontjai… gombot. A megnyíló ablakban az adott rögzítés során jelzett figyelmeztetések és hibák időpontjait tekintheti meg, amennyiben ezek meghatározhatók. Jelöljön ki egy bejegyzést, majd az Enter billentyűvel vagy a Lejátszás a kijelölt pozíciótól gombbal indítsa el a felvételt. Ha az FFmpeg nem közölt pontos médiaidőt, a program becsült értékként jelöli az időpontot. A főablak Felvételek > Felvételi problémák időpontjai… parancsa ezzel szemben az aktuális felvételi mappa logs alkönyvtárában található legutóbb módosított napló alapján jeleníti meg a problémák időpontjait. Ebből a párbeszédablakból nem indíthat közvetlenül lejátszást, az Adatok másolása gombbal azonban a vágólapra helyezheti a listát.

A **Felvételek > Felvételi értesítések…** ablakban megadhatja, hogyan tájékoztassa a program a felvétel sikeres megkezdéséről és befejezéséről. Az alapértelmezett beállítás a **Párbeszédablak megjelenítése**. A **Bemondás és mentés az értesítési előzményekbe** beállítás esetén rövid tájékoztatást hall, a részletes üzenet pedig bekerül az előzményekbe. A **Csak mentés az értesítési előzményekbe** lehetőség választásakor a program nem jelenít meg párbeszédablakot, és nem is mondja be ezeket az értesítéseket. A bejegyzéseket a **Nézet > Értesítési előzmények…** ablakban olvashatja el. A beállítás a hibákról és figyelmeztetésekről szóló üzenetek megjelenítését nem érinti.

Ha egy helyi felvételből külön fájlba szeretne menteni egy részletet, helyezzen el benne előbb legalább egy könyvjelzőt a **Könyvjelző hozzáadása…** paranccsal. Ezután válassza a **Lejátszás > Felvételrészlet mentése…** parancsot. A mentendő részlet kezdő- és végpontját a meglévő könyvjelzők, illetve a felvétel eleje és vége közül választhatja ki. A program a háttérben új MKV-fájlt készít: az első videósávot, ha van ilyen, H.264-kódolással, az összes hangsávot pedig AAC-kódolással menti. Az újrakódolás veszteséges. A feliratok és a fejezetek nem kerülnek bele az új fájlba. Az eredeti felvétel változatlan marad, és a program nem ír felül meglévő célfájlt. Ha a mentés közben leállítja a lejátszást, másik felvételre vált vagy bezárja a lejátszót, a művelet megszakad.

### Rögzítési formátumok {#recording-formats}

A Felvételek > Rögzítési formátum menüben az alábbi lehetőségek közül választhat:

- Eredeti minőség (újrakódolás nélkül, MKV): a szolgáltató által küldött kép- és hangadatokat érintetlenül menti, valamennyi hangsávval és feliratsávval együtt.
- **MP4 – eredeti videó, AAC-hang**: a program a videósávokat újrakódolás nélkül menti, a hangsávokat pedig AAC-formátumba alakítja, sávonként 192 kbit/s célértékű bitsebességgel. A feliratok és a teletext kimaradnak.
- Újrakódolás x264 használatával (MKV vagy MP4): a képet és a hangot átkódolja (utóbbit AAC-formátumba); a feliratok kimaradnak. Kisebb fájlméret érhető el, de ez nem garantált; a művelet lényegesen nagyobb processzorterheléssel jár.
- Csak hang (MP3 V0, FLAC, WAV, AAC M4A vagy Opus): képadatok nélkül menti a hangot; különösen rádióadások rögzítésére alkalmas.

Ha az adás csak hangot tartalmaz, a program hangrögzítési formátumot használ. Az **MKA – minden hangsáv eredeti kódolással** beállítással az összes hangsáv egyetlen Matroska-hangfájlba kerül, újrakódolás nélkül. Ha valamelyik sáv így nem menthető, válasszon másik hangformátumot.

### Ütemezett felvételek {#scheduled-recordings}

Egy későbbi vagy éppen sugárzott műsor rögzítését a Felvétel ütemezése gombbal időzítheti a Műsorújság megtekintése, a Most adásban vagy a Műsorújság időpont szerint ablakban, illetve az azonos nevű paranccsal a megfelelő keresési találat helyi menüjében. Ha közvetlenül egy csatorna helyi menüjéből választja ezt a parancsot, először annak műsorújsága nyílik meg, hogy kijelölhesse a kívánt műsort.

Ha az ütemezett felvétel elmaradt, sikertelen volt vagy csak részben készült el, a Felvétel pótlása a műsorarchívumból… paranccsal külön fájlba töltheti le az adást, amennyiben az továbbra is elérhető az archívumban, és a felvételi kapcsolatok korlátozása ezt megengedi.

A Felvételek > Ütemezett felvételek… ablak alapértelmezés szerint valamennyi ütemezett, várakozó, folyamatban lévő és lezárt felvételi bejegyzést felsorolja, feltüntetve az időpontot, a címet, a csatornát, az állapotot és a formátumot.

- A kijelölt felvételnél az Alkalmazásgomb vagy a Shift+F10 megnyitja a helyi menüt, amelyből a Frissítés, a Mégse és a Törlés érhető el. A Mégse parancs itt a legelső kijelölt felvétel megszakítására szolgál, nem az ablak bezárására; a Felvétel megszakítása gomb ugyanezt a műveletet végzi.
- A csatorna műsorújságában kijelölt adáshoz a Rögzítés naponta gombbal mindennapos, a Rögzítés hetente gombbal hetenkénti felvételt ütemezhet. Az Azonos című műsorok rögzítése gombbal felvételi szabályt hozhat létre: a futó alkalmazás e szabály alapján keresi meg az adott csatorna műsorújságában a további alkalmakat. A műsorújság sikeres importálása után a program újabb keresést kezdeményez. Ha egy keresés már folyamatban van, az új csak annak befejezése után indul el.
- A listában egyszerre több felvétel is kijelölhető; a Ctrl+A az összes sort kiválasztja.
- A Delete billentyű és a Törlés gomb a kijelölt, lezárt állapotú felvételi bejegyzéseket távolítja el a listából, külön megerősítés nélkül. A médiafájlokat nem törli. A még el nem kezdődött vagy folyamatban lévő felvételt előbb a Felvétel megszakítása gombbal szakíthatja meg. Ha egy lezárt sorozatfelvételi szabályt töröl, a hozzá tartozó, még ütemezett bejegyzések is kikerülnek a listából.
- Az Escape bezárja az ablakot.

Az ütemezett felvételek külön beavatkozás nélkül elindulnak, amennyiben a program fut; ez akkor is igaz, ha a főablak a rendszertálcára van minimalizálva. Az ablak tartalma megnyitáskor, valamint minden rögzítés elindulásakor, befejezésekor vagy megszakításakor automatikusan frissül, ezért a Frissítés parancsra csak ritkán van szükség.

Ha egy Stalker Portal-csatorna adásának rögzítését ütemezte, a program az indítás időpontjában új lejátszási URL-címet kér a portáltól. Ha a portál nem válaszol, a felvételi időszak végéig újra megkísérli a kapcsolódást, ahelyett hogy azonnal sikertelennek minősítené a felvételt.

Ha egy új felvétel részben vagy egészben ugyanarra az időszakra esik, mint egy korábban ütemezett rögzítés, a program még az ütemezés véglegesítése előtt figyelmezteti. A szolgáltató korlátozhatja az egyidejűleg használható adatfolyamok számát.

Ha van még el nem kezdődött ütemezett felvétel, a program kilépés előtt megerősítést kér. Ezekhez a felvételekhez az alkalmazásnak futnia kell; amíg be van zárva, nem kezdődhetnek meg.

Windows rendszeren a Felvételek > Automatikus alvó állapot tiltása rögzítés közben lehetőség alapértelmezés szerint engedélyezve van. A program arra kéri a Windowst, hogy felvételek közben ne váltson automatikusan alvó állapotba. Ez nem akadályozza meg sem a kijelző kikapcsolását, sem azt, hogy a felhasználó alvó állapotba helyezze a számítógépet, például a laptop fedelének bezárásával.

Az Ébresztés az ütemezett felvételekhez (Windows) beállítás alapértelmezés szerint ki van kapcsolva. A funkció engedélyezésekor a program a következő felvétel kezdete előtt 60 másodperccel esedékes ébresztést kér a Windowstól, az ütemezési ráhagyást is figyelembe véve. A programnak futnia kell, és a Windows energiagazdálkodási beállításainak, valamint a számítógép hardverének támogatnia kell az ébresztési időzítőket. Kikapcsolt számítógépet így nem lehet bekapcsolni. Az ütemezés módosításakor vagy törlésekor a program frissíti, kilépéskor pedig eltávolítja az időzítőt.

Az Ütemezett felvételek ablak Felvételi ütközések… gombja a kijelölt bejegyzéssel időben átfedő felvételeket sorolja fel, az ütemezési ráhagyást is figyelembe véve. A részletek között a csatorna, a szolgáltatói fiók beállított elnevezése és a tényleges felvételi időszak is szerepel. Az Időpontok módosítása… gombbal megnyithatja az időzítés szerkesztőablakát. Az ütközésről szóló megerősítő párbeszédablakban szintén áttekintheti ezeket az adatokat, majd az Ütemezés ennek ellenére gombbal folytathatja a műveletet. Ha ismert az adott fiók felvételi kapcsolati kerete, a program csak annak felvételeit hasonlítja össze; ennek hiányában az időbeli átfedéseket mutatja, és nem állítja, hogy azok túllépnek egy szolgáltatói korlátot.

A Felvételek > Felvételi kapcsolatok korlátai… ablakban szolgáltatói fiókonként 1–64 kapcsolatot engedélyezhet a rögzítések számára, vagy 0 megadásával kikapcsolhatja a külön korlátozást. Vegye figyelembe a lejátszáshoz és más eszközök használatához szükséges kapcsolatokat; a program nem állapítja meg a szolgáltató tényleges korlátját. Ütemezéskor ellenőrzi az azonos, ismert fiókhoz tartozó egyidejű felvételi kapcsolatok legnagyobb számát. A keret túllépése esetén megerősítést kér, ismeretlen keretnél az időbeli átfedésre figyelmeztet. Betelt keretnél új felvételt nem indít, a már folyamatban lévőket azonban nem állítja le. A lejátszó helyben tárolt adatfolyamát használó felvétel nem igényel új szolgáltatói kapcsolatot. Az egyszerre egyetlen adatfolyamot engedélyező fiókokra vonatkozó korábbi védelmi intézkedések továbbra is érvényesek.

Az **Ütemezett felvételek** ablakban jelöljön ki egy ismétlődő felvételt vagy egy sorozatfelvételt. A Shift+F10 billentyűkombinációval nyissa meg a helyi menüt, majd válassza a **Felvételi szabály szüneteltetése…** parancsot. Adja meg a szünet első és utolsó napját. Az időszak mindkét megadott napot magában foglalja. A program a műsor kezdetének helyi dátumát veszi alapul akkor is, ha a ráhagyás miatt a rögzítés már az előző este elkezdődne. Jóváhagyás előtt ellenőrizheti az első kimaradó felvétel és a szünetet követő első alkalom időpontját, ha ezek az adatok már rendelkezésre állnak. A szünet lejártával a program ismét a szabály szerint rögzít. Ha a megadott időszak vége előtt szeretné visszaállítani az eredeti ütemezést, nyissa meg újra ezt a párbeszédablakot, és jelölje be a **Szüneteltetés megszüntetése** lehetőséget.

A **Kijelölt felvételek időpontjainak exportálása naptárba…** paranccsal több, még el nem kezdődött ütemezett felvétel adatait egyetlen ICS-formátumú naptárfájlba mentheti. A kijelölt tételek között nem lehet szüneteltetés miatt kimaradó alkalom. Minden bejegyzés a rögzítés kezdetét és végét tartalmazza, a beállított ráhagyással együtt.

Az **Ütemezett felvételek** ablakban a Ctrl+F billentyűkombinációval léphet a **Szűrés cím vagy csatorna szerint** mezőre. Az **Ütemezett felvételek nézete** választómezővel tovább szűkítheti a listát. A **Következő 7 nap** nézet az elkövetkező egy hétben indításra váró felvételeket sorolja fel, a szüneteltetés miatt kimaradó alkalmak nélkül. A **Sikertelen, elmaradt és részleges** nézetben a három állapot valamelyikével jelölt tételek jelennek meg. A **Szüneteltetésre beállított felvételi szabályok** nézetben azokat az ütemezett felvételeket és sorozatfelvételi szabályokat tekintheti meg, amelyekhez jelenleg érvényes vagy később kezdődő szüneteltetési időszak tartozik. A teljes lista megjelenítéséhez törölje a keresőkifejezést, és válassza az **Összes** nézetet.

Az ütemezett felvételek helyi menüjében további négy parancs található:

- Egy alkalom kihagyása: ismétlődő felvételnél csak a legközelebbi esedékes rögzítés marad el. A program megerősítést kér, majd közli a soron következő felvétel időpontját. Maga a felvételi szabály változatlan marad.
- Ismétlés a hét kijelölt napjain…: válassza ki, hogy a még el nem kezdődött felvétel a hét mely napjain ismétlődjön. A művelethez egyetlen olyan felvételt jelöljön ki, amelyhez nem tartozik sorozatfelvételi szabály. Ha csak egyetlen alkalommal szeretne rögzíteni, szüntesse meg valamennyi nap kijelölését.
- A kijelölt felvétel ráhagyása…: az általános beállítás helyett a műsor kezdete előtt, illetve a vége után rögzítendő többletidőt külön-külön adhatja meg. Mindkét érték a 0–180 perces tartományban állítható be. Ismétlődő felvételnél „A ráhagyás a későbbi alkalmakra is vonatkozzon” lehetőséggel ugyanazt a beállítást alkalmazhatja a további felvételekre.
- Másik adásidőpont vagy forrás keresése…: a program megkeresi a műsor további sugárzásait a következő 14 nap műsorújságjában. Az eredményeket az Ugyanaz az epizód, a Lehetséges ismétlés vagy az Azonos időpont, másik forrás jelöléssel különbözteti meg, és azt is feltünteti, ha valamelyik adás rögzítése másik felvétellel ütközne. Jelölje ki a kívánt adást, majd erősítse meg, hogy az eredeti helyett azt szeretné rögzíteni. A program csak a keresés első 100 találatát jeleníti meg.

### Ütemezési ráhagyás {#schedule-padding}

A műsorok a gyakorlatban nem mindig pontosan a meghirdetett időben kezdődnek vagy fejeződnek be. A Felvételek > Ütemezési ráhagyás… beállítással megadhatja, hány perccel a műsor kezdete előtt induljon el az ütemezett felvétel, illetve a tervezett befejezés után mennyi ideig folytatódjon. A kézzel indított rögzítéseket ez a beállítás nem érinti. Az archív műsorok letöltésekor ugyanez a ráhagyás érvényesül: ha a szolgáltató ezt lehetővé teszi, a program a beállított időtartamokkal kibővíti a lekért időszakot, és ismét megkísérli a letöltést, ha az elkészült fájl lejátszási ideje rövidebb a műsor várható időtartamánál.

### A számítógép leállítása a felvételek után {#shutdown-after-recordings}

A Felvételek > A számítógép leállítása a felvételek befejezése után lehetőség engedélyezésekor a program a rögzítési feladatok lezárulta után kezdeményezi a gép automatikus kikapcsolását. A beállítás csak az aktuális munkamenetben érvényes; a program újraindításakor ismét engedélyezni kell. Ha a bekapcsoláskor nincs folyamatban vagy előkészítés alatt álló, illetve ütemezett rögzítési feladat, a program későbbi felvételre vár. A funkció például késő éjszakára ütemezett felvétel esetén lehet hasznos.

A program megvárja a folyamatban lévő és az indításra váró felvételek lezárását; az archív műsor letöltésének előkészítése is függőben lévő feladatnak számít. Amikor a leállítás feltételei teljesülnek, egy ablak 60 másodperces visszaszámlálást jelenít meg. A fókusz a Leállítás megszakítása gombra kerül: a visszaszámlálás megállításához ezt a gombot aktiválja, például az Enter billentyűvel. Ne az Escape billentyűt használja: ebben a verzióban az csak elrejti az ablakot, a visszaszámlálás folytatódik. A Leállítás most gomb azonnali kikapcsolást kezdeményez, ha a feltételek továbbra is teljesülnek. Új rögzítési feladat esetén a program elhalasztja a kikapcsolást. A sikeres megszakítás kikapcsolja az automatikus leállítást; ha a beállítás mentése meghiúsul, a funkció bekapcsolva maradhat.

Ha rögzítés közben kezdeményezi a kilépést, a program felsorolja a folyamatban lévő felvételeket, és megerősítést kér. Az alapértelmezett válasz a **Nem**. Ha ezt választja, a rögzítés folytatódik. Ha jóváhagyja a kilépést, az alkalmazás leállítja a rögzítéseket, és megvárja a fájlok lezárására indított műveletek befejezését.

## Átküldés {#casting}

Az átküldéssel a helyi hálózaton található televízión, hangszórón vagy más lejátszóeszközön lejátszhatja egy csatorna adását. A támogatott eszközök közé tartoznak a Chromecast- és más Google Cast-eszközök, a DLNA- és UPnP-megjelenítők, a Sonos-hangszórók, a Roku-lejátszók, valamint a Kodi. Az AirPlay kizárólag hangátküldésre használható olyan RAOP-kompatibilis fogadóeszközökkel, amelyek nem igényelnek párosítást vagy jelszót. AirPlay használatakor a videók képe nem továbbítható. Átküldés közben a mentett pozíciók és az élő adás helyi tárolása nem használhatók, és a munkamenet a kapcsolatokat korlátozó szolgáltatóknál egy kapcsolatnak számít.

A Fájl > Átküldés ide… parancs megkeresi a hálózaton elérhető eszközöket, majd típusukkal együtt felsorolja őket. Jelölje ki a kívánt eszközt, és válassza a Kapcsolódás parancsot. A kapcsolat létrejötte után a csatorna elindításakor a program a kiválasztott eszközre küldi az adást. A Sonos-hangszórók csak a csatorna hangját játsszák le. A kapcsolat megszakításához válassza ismét a Fájl > Átküldés ide… parancsot.

Ha valamely csatorna adásához egyedi HTTP-fejlécek szükségesek, a program helyi közvetítőkiszolgálón keresztül biztosítja, hogy a fogadó eszköz ezekkel a fejlécekkel férjen hozzá az adáshoz.

A beépített lejátszó Átküldés gombja és Ctrl+C billentyűparancsa, valamint a Lejátszó > Átküldés / kapcsolódás… (Ctrl+Shift+C) parancs egyaránt ezt a műveletet indítja.

Az átküldéshez a számítógépnek és a fogadó eszköznek ugyanahhoz a helyi hálózathoz kell kapcsolódnia.

## Fiókadatok {#account-info}

A Fájl > Fiókadatok (Ctrl+Shift+A) ablak megjeleníti az Xtream Codes- és Stalker Portal-fiókok állapotát. A részletekből megtudhatja, hogy a fiók aktív-e, mikor jár le, hány napig érvényes még, illetve próbafiókról van-e szó. Emellett az engedélyezett és az éppen használt párhuzamos kapcsolatok száma is megjelenik. A program a lejátszási listák internetes címeiből felismert fiókokat is felsorolja.

Válasszon fiókot a listából; a részletes adatok az alatta található, csak olvasható mezőben jelennek meg. A Frissítés ismét lekéri az adatokat a szolgáltatótól, az Adatok másolása pedig a vágólapra helyezi őket. A fiókadatok között a program nem jeleníti meg a jelszavakat.

## Beállítások {#options}

A Beállítások menüben szabályozhatja a program működését. A változtatásokat az alkalmazás azonnal menti.

- Használandó médialejátszó: lásd a Médialejátszó című részt.
- Előnyben részesített hangsáv: lásd az azonos című szakaszt.
- Nyelv: lásd a Nyelv című részt.
- Minimalizálás a rendszertálcára: lásd a Rendszertálca című részt.
- Lejátszó megjelenítése az Enter lenyomására: ha engedélyezve van, az adás elindításakor megjelenik a beépített lejátszó ablaka. Kikapcsolt állapotban a lejátszás elindul, miközben a fókusz a csatornalistán marad.
- Az adás URL-címének megjelenítése: engedélyezésekor a főablakban az Epizódleírás után az „Az adás URL-címe” mező is megjelenik.
- Frissítések automatikus keresése: lásd a Frissítések című részt.
- Automatikus bemondások: megadhatja a lejátszással és a csatornákkal kapcsolatos tájékoztatás részletességét. A választható szintek: Nincs, Csak hibák, Fontos események és Részletes állapotjelentés.
- Billentyűparancsok: megtekintheti a főablak és a beépített lejátszó összes módosítható parancsát és a hozzájuk tartozó billentyűkombinációkat. Jelölje ki a módosítandó parancsot, válassza a Billentyűparancs szerkesztése gombot, majd adja meg az új kombinációt. Üres érték megadásával visszaállíthatja a kijelölt parancs alapértelmezett kombinációját; az Összes visszaállítása gombbal pedig valamennyi alapértéket. A program nem fogad el ütköző hozzárendeléseket. A módosításokat azonnal menti; a menükben az új kombinációk az alkalmazás újraindítása után jelennek meg.
- Az Automatikus bemondások menüben a Lejátszás, a Feliratok és a Műsorújság bemondásait külön-külön is engedélyezheti vagy letilthatja.
- A Beállítások exportálása… paranccsal titkosított biztonsági mentést készíthet a lejátszási listákról, a műsorújság-forrásokról, a kedvencekről és az egyéni beállításokról. A teljes mentés az ütemezett felvételek adatait, a műsorkezdési értesítéseket és a mentett műsorkeresések találati előzményeit is tartalmazza; magukat a médiafájlokat nem. Exportáláskor adjon meg új jelszót a készülő mentéshez, majd írja be ismét megerősítésként, és válassza ki a fájl mentési helyét. A mentett adatok visszaállítására a Beállítások importálása… parancs szolgál. Az importálás nem indítható folyamatban lévő rögzítés vagy letöltés közben; az archív műsor letöltésének előkészítése is kizáró feltétel. A program előbb ismerteti a helyreállítási másolat készítésének célját. Ezután a jelenlegi beállításokról külön, titkosított másolatot készít, amelyhez szintén új jelszót kell megadnia és megerősítenie. Csak a helyreállítási másolat sikeres mentése és ellenőrzése után választhatja ki az importálandó fájlt; ekkor annak eredeti jelszavát kell megadnia. Ha nem ad meg jelszót, vagy a megerősítéskor eltérő értéket ír be, a program figyelmeztet, és újból bekéri az adatot. Helytelen importálási jelszó esetén hibaüzenettel megszakad a művelet; új kísérlethez indítsa el ismét az importálást. A Mégse választásakor a jelenlegi beállítások változatlanok maradnak. A teljes mentés visszaállítása az ütemezett felvételek és az értesítések bejegyzéseit is lecseréli; a régebbi, kizárólag beállításokat tartalmazó mentés ezeket megőrzi. Az adatok cseréjéhez külön jóváhagyás szükséges, majd az alkalmazást ismét el kell indítani. Őrizze meg az egyes mentésekhez tartozó jelszavakat. A biztonsági mentés jelszava nem a Beállítások menü megnyitására szolgál.

### Nyelv {#language}

A Beállítások > Nyelv menüpontban választhatja ki a program felületi nyelvét. Az Automatikus beállítás a Windows vagy az asztali környezet nyelvét követi; ha ahhoz nem érhető el fordítás, a program angolul jelenik meg. Az új nyelv teljes körű alkalmazásához újra kell indítani a programot.

A program angol, spanyol, arab, brazíliai portugál, francia, német, orosz, török, olasz, lengyel, hindi, egyszerűsített kínai, japán és magyar nyelven érhető el. A fordítások javítását és új nyelvek hozzáadását a fejlesztő örömmel fogadja; további részletekért lásd a Segítségkérés című részt.

### Rendszertálca {#system-tray}

Ha a Beállítások > Minimalizálás a rendszertálcára lehetőség engedélyezve van, a főablak bezárásakor vagy minimalizálásakor az alkalmazás nem lép ki, hanem az értesítési területen fut tovább. Így az ütemezett felvételek a háttérben is elindulhatnak és folytatódhatnak. A rendszertálca ikonjának aktiválásával újból megjelenítheti a főablakot. Az ikon helyi menüjében többek között az Ablak visszaállítása, a Lejátszásvezérlők, folyamatban lévő felvétel esetén a Rögzítések leállítása, valamint a Kilépés található. A Kilépés parancs a program teljes bezárását kezdeményezi. Az alkalmazás szükség esetén figyelmeztet a folyamatban lévő rögzítésekre és letöltésekre, az indításra váró felvételekre, valamint a még esedékes műsorkezdési értesítésekre. Az ütemezett felvételeknél a cím mellett a helyi idő szerinti felvételi időszak is megjelenik. A megerősítő párbeszédablakokban dönthet úgy, hogy mégsem lép ki.

A program teljes bezárásához használja a Fájl > Kilépés (Ctrl+Q) parancsot.

## Frissítések {#updates}

A webhelyről telepített program beépített frissítővel rendelkezik. A Súgó > Frissítések keresése… paranccsal ellenőrizheti, elérhető-e új verzió. A Beállítások > Frissítések automatikus keresése lehetőség engedélyezésekor a program ugyanezt időnként a háttérben is elvégzi.

A Microsoft Store-ból telepített példányban a 0.4.73-as verziótól a Frissítések keresése… parancs az áruház erre szolgáló oldalát nyitja meg. Az új verziót maga az áruház telepíti. A webhelyről telepített példányokra továbbra is az alábbi, beépített frissítési eljárás vonatkozik.

Ha új verzió érhető el, a program ismerteti a változásokat, majd megkérdezi, kívánja-e telepíteni. A letöltött csomagot a telepítés megkezdése előtt ellenőrzi. Folyamatban lévő rögzítés vagy letöltés esetén, valamint archív műsor letöltésének előkészítése alatt a program az érintett műveletek befejezéséig elhalasztja a frissítések keresését, illetve a telepítéshez szükséges kilépést. A teljes frissítési folyamat során egyetlen ablak látható, amely minden lépésnél közli, mi történik. Letöltés közben a Mégse gombbal szakíthatja meg a műveletet. Az ablak a program bezárása és a telepítés során sem tűnik el, végül pedig értesít az új verzió elindulásáról. A beállítások, a kedvencek és a felvételek megmaradnak.

A hordozható Rust-csomagok frissítésének módja az adott operációs rendszertől is függhet; kövesse a frissítő utasításait.

A Súgó > Újdonságok parancs a változásnaplót verziók szerint rendezve jeleníti meg. Alapértelmezés szerint a változásnaplóban szereplő három legfrissebb verzió bejegyzései láthatók; a Korábbi kiadások megjelenítése gombbal a teljes előzménylistát is megnyithatja, a Régebbi kiadások elrejtése gombbal pedig ismét összecsukhatja. A lokalizálásra átadott, lefordított bejegyzések magyarul jelennek meg, a többi angolul olvasható. Ha a programban látható kiadási előzmények nem tartalmazzák a legújabb verziót, a projekt kiadási oldalán található változásnaplóban ellenőrizheti a hiányzó információkat.

## Hibaelhárítás {#troubleshooting}

- A Súgó > Naplómappa megnyitása paranccsal az alkalmazás általános naplójának mappáját érheti el. Itt található az iptvclient_epg_debug.log fájl, amely a műsorújság importálásának naplóbejegyzéseit is tartalmazza. A felvételek külön naplófájljai ehelyett az adott felvétel mentési mappáján belüli logs alkönyvtárban találhatók. Az aktuális felvételi mappát a Felvételek > Felvételek mappájának megnyitása paranccsal érheti el. A helyi naplók bizalmas adatokat is tartalmazhatnak; megosztásuk előtt ellenőrizze a tartalmukat.
- A Súgó > Napló- és hibakeresési adatok másolása parancs jelentést helyez a vágólapra. Ebben szerepel a program verziója, az operációs rendszer típusa, a konfigurációs fájl elérési útja, a műsorújság használatának állapota, a beállított lejátszási listák és az aktív felvételek száma. A napló utolsó, legfeljebb 128 KiB-nyi része is bekerül. A program a teljes naplósort szögletes zárójelek közé írt három csillaggal helyettesíti, ha felismerhető hozzáférési adatot vagy internetes címet észlel benne. A helyi napló változatlan marad. A szűrés csak a naplórészletre vonatkozik: a konfigurációs fájl elérési útjában például a Windows-felhasználó neve is szerepelhet, amelyet a jelentés ezen részében nem fed el a program. Nyilvános hibabejelentésbe illesztés előtt ezért mindig ellenőrizze a teljes szöveget, és távolítsa el a bizalmas adatokat.

Gyakori problémák:

- A csatorna nem játszható le: sok szolgáltató fiókonként egyszerre csak egy adatfolyamot engedélyez. Állítsa le az ugyanahhoz a fiókhoz tartozó egyéb lejátszást, rögzítést vagy letöltést, majd próbálja újra.
- Egy csatornához nem jelenik meg műsorújság: ellenőrizze, hogy valamelyik beállított műsorújság-forrás tartalmazza-e az adott csatornát, majd frissítse az adatokat.
- A lejátszás akadozik: a beépített lejátszó automatikusan szabályozza a pufferelést. Ha nagyobb pufferelési tartalékot szeretne, előbb lépjen ki teljesen a programból, majd készítsen biztonsági másolatot az iptvclient.conf fájlról. Ezután a fájlban növelheti az internal_player_buffer_seconds és az internal_player_max_buffer_seconds értékét. Mindkettő másodpercben értendő. A program a második értéket legfeljebb 300 másodpercre korlátozza, és szükség esetén az elsőt is ehhez igazítja. A módosítás után indítsa el ismét az alkalmazást.
- A Műsorarchívum azt jelzi, hogy egy műsor nem érhető el: a kijelölt adás valószínűleg már kívül esik az archívumban elérhető időszakon.

## Billentyűparancsok {#keyboard-shortcuts}

Az alábbiak az alapértelmezett hozzárendelések. A módosítható billentyűparancsok az egyéni beállításoktól függhetnek.

Környezetérzékeny súgó:

- F1: az éppen használt kezelőelemhez vagy funkcióhoz tartozó súgó megnyitása.

A főablakban:

- Ctrl+M: Lejátszási lista kezelése.
- Ctrl+E: Műsorújság kezelése.
- Ctrl+I: Műsorújság importálása az adatbázisba.
- Ctrl+W: Most adásban.
- Ctrl+Shift+A: Fiókadatok.
- Ctrl+D: a kijelölt csatorna hozzáadása a kedvencekhez, illetve eltávolítása onnan.
- Delete: a kijelölt, kedvencként megjelölt csatorna eltávolítása a kedvencek közül, az aktuális kategóriától függetlenül.
- Ctrl+Shift+R: a kijelölt csatorna adásának rögzítése, illetve a felvétel leállítása.
- Ctrl+Shift+D: a folyamatban lévő archív műsorletöltések ablakainak megjelenítése.
- Ctrl+Shift+J: a beépített lejátszó megjelenítése.
- Ctrl+0: visszatérés az előző csatornához.
- Ctrl+H: választás a legutóbb lejátszott csatornák közül.
- Ctrl+G: csatornaszám megadása.
- Ctrl+Shift+I: az aktuális csatorna nevének, a jelenlegi és a következő műsor adatainak, valamint a rögzítés állapotának bemondása.
- Ctrl+Shift+P: lejátszás vagy szüneteltetés a beépített lejátszóban.
- Ctrl+Shift+S: a beépített lejátszó leállítása.
- Ctrl+Shift+C: átküldés vagy kapcsolódás.
- Ctrl+Fel és Ctrl+Le: a beépített lejátszó hangerejének módosítása két százalékpontos lépésekben.
- Ctrl+Shift+M: némítás be- és kikapcsolása a beépített lejátszóban.
- Enter: a kijelölt csatorna adásának elindítása; műsorújság-találatnál az élő adás vagy az archív műsor megnyitásának kezdeményezése a sugárzás idejétől függően.
- Alkalmazásgomb vagy Shift+F10: a kijelölt csatorna helyi menüjének megnyitása.
- Ctrl+Q: kilépés a programból.

A beépített lejátszóban:

- Szóköz: a fókuszban lévő gomb aktiválása (például Szüneteltetés vagy folytatás).
- Ctrl+P: lejátszás vagy szüneteltetés.
- Ctrl+S: leállítás és a lejátszóablak elrejtése.
- Ctrl+R: rögzítés indítása vagy leállítása.
- Fel és Le nyílbillentyű: a hangerő módosítása 2 százalékpontos lépésekben; a Ctrl billentyűt nyomva tartva 5 százalékpontonként.
- A: következő hangsáv.
- S: váltás a feliratsávok között.
- I: az aktuális csatorna nevének, a jelenlegi és a következő műsor adatainak, valamint a rögzítés állapotának bemondása.
- Shift+S: a feliratok automatikus felolvasásának be- vagy kikapcsolása.
- C: az aktuális, ennek hiányában a legutóbb megjelent felirat felolvasása.
- Page Up és Page Down: lépkedés a már megjelent feliratok között visszafelé, illetve előre.
- D: hangkimeneti eszköz kiválasztása (csak VLC-motorral).
- Ctrl+C: átküldés.
- F11: a teljes képernyős nézet be- vagy kikapcsolása; az Escape billentyűvel visszatérhet az ablakos nézethez.
- M: némítás be- és kikapcsolása.
- Ctrl+Bal vagy Ctrl+Jobb: 10 másodperces vissza-, illetve előreugrás igény szerinti videónál (VLC-motorral, ha a pozíció módosítható).
- Ctrl+Shift+Bal vagy Ctrl+Shift+Jobb: 60 másodperces vissza-, illetve előreugrás igény szerinti videónál (VLC-motorral, ha a pozíció módosítható).
- Ctrl+T: lejátszási pozíció megadása (VLC-motorral, az időpontra ugrást támogató tartalomnál).
- T: az eltelt, a teljes és a hátralévő lejátszási idő bemondása.
- Ctrl+PageUp vagy Ctrl+PageDown: előző, illetve következő epizód.
- Ctrl+W: a lejátszóablak elrejtése; a lejátszás folytatódik.
- Ctrl+Q: a lejátszás leállítása és a lejátszóablak elrejtése.

A Lejátszási lista kezelése és a Műsorújság kezelése ablak forráslistáiban:

- F2: átnevezés.
- Delete: a kijelölt forrás eltávolítása.

## Segítségkérés {#support}

Kérdésekhez, hibajelentésekhez és a kiadásokkal kapcsolatos hírekhez az alábbi csatornákat használhatja:

- SerrebiProjects Telegram-csoport: https://t.me/SerrebiProjects
- Hibajelentések és javaslatok a Rust-változathoz a GitHubon: https://github.com/serrebidev/Accessible-IPTV-Client-Rust/issues — az eredeti projekt hibajegyei a Forgejo felületén: https://git.serrebiradio.com/serrebi/Accessible-IPTV-Client/issues

A Súgó > Névjegy… paranccsal megnyithatja az éppen használt verzió adatait tartalmazó ablakot; innen a Telegram-csoportra, valamint a projekt Forgejo- és GitHub-oldalára mutató hivatkozásokat is elérheti. Hibajelentés készítésekor a Súgó > Napló- és hibakeresési adatok másolása paranccsal a kivizsgáláshoz szükséges technikai adatokat is a vágólapra helyezheti.

A Súgó > Probléma bejelentése a GitHubon… paranccsal megnyithatja a hibabejelentő párbeszédablakot. Adjon meg egy rövid, egysoros címet, és írja le, milyen műveletet végzett, mi történt, illetve milyen eredményt várt. Ne adjon meg bejelentkezési vagy más bizalmas adatokat, mert a program a megadott szöveget az internetes cím részeként továbbítja. A böngészőben megnyitott hibabejelentő oldalon a cím és a leírás előre ki van töltve; utóbbi a program verzióját, valamint az operációs rendszer és a célarchitektúra azonosítóját is tartalmazza. Jelentkezzen be saját fiókjába, majd a létrehozásra szolgáló gombbal küldje el a bejelentést. Ha az oldal nem nyílik meg, válassza az Újrapróbálkozás vagy a Bejelentés másolása gombot; utóbbival megőrizheti a vágólapon a beírt címet és leírást.

## Lejátszás, ütemezés és biztonsági mentés {#personal-tools}

A Nézet > Értesítési előzmények… ablak a program értesítési sorába került legutóbbi 200 üzenetet őrzi meg az aktuális munkamenetben. Jelöljön ki egy bejegyzést, majd a Részletek mezőben olvassa el annak teljes szövegét; a Frissítés gombbal újra betöltheti a listát, az Adatok másolása gomb pedig a kijelölt üzenet szövegét a vágólapra helyezi. Az előzményekben és a másolt szövegben a program elfedi az URL-ekben és a bejelentkezési adatokat tartalmazó sorokban felismerhető hozzáférési adatokat. Ez nem garantálja, hogy egy tetszőleges üzenet minden személyes adata rejtve marad. Az Előzmények törlése parancs megerősítést kér. Az előzmények az alkalmazás bezárásakor elvesznek; a meglévő naplófájlokat ez a funkció nem módosítja.

A műsorkezdési értesítések mentése és a műsorkeresések találati előzményeinek írása a háttérben történik. A beállítások exportálásakor a titkosítás és a mentési fájl írása is a háttérben zajlik. Sikertelen íráskor a korábban mentett adatok megmaradnak. A hibás értesítési vagy felvételi állapotbejegyzéseket a program az eredeti fájl biztonsági másolatának elkészítése után hagyja ki. Ha a másolat nem készíthető el, az eredeti fájl védelmében letiltja a módosításokat. A felvételek kísérőadatainak olvasását és írását azonos méretkorlát szabályozza; a korlátot meghaladó új nyilvántartás nem írja felül a korábbit.

A Nézet > Kedvenclisták… paranccsal legfeljebb 50 elnevezett listát kezelhet, listánként legfeljebb 2000 csatornával. Ezek a listák a Kedvencek kategóriától függetlenek. Csatorna hozzáadásához előbb jelölje ki azt a főablakban, majd nyissa meg a Kedvenclisták ablakot, válassza ki a kívánt listát, és használja a Kijelölt csatorna hozzáadása gombot. A csatornák sorrendjét a Feljebb helyezés és a Lejjebb helyezés gombbal, illetve a Ctrl+Fel és a Ctrl+Le billentyűkombinációval módosíthatja. Az átmenetileg elérhetetlenné vált csatorna helye megmarad a listában. Ha a csatorna ismét elérhető, innen újra elindíthatja a lejátszást.

A Kedvenclisták ablakban a Kedvenclista exportálása… paranccsal .aiptvfav kiterjesztésű fájlba mentheti a kijelölt listát, így biztonsági másolatot készíthet róla, vagy átviheti egy másik számítógépre. A Kedvenclista importálása… parancs beolvassa a fájlt, annak csatornáit összeveti a beállított lejátszási listákkal, majd új kedvenclistát hoz létre. Azok a csatornák, amelyekhez a program nem talál egyezést, hiányzóként megjelölve a listában maradnak, amíg ismét elérhetővé nem válnak.

Az elnevezett kedvenclistában jelöljön ki egy elérhetetlenné vált csatornát, majd válassza a Másik csatorna hozzárendelése… parancsot. Keresse meg a helyettesítő csatornát, és erősítse meg döntését. A bejegyzés megőrzi a listában elfoglalt eredeti helyét.

## Mentett műsorkeresések {#saved-programme-searches}

Az ütemezett felvételek elindításához, a műsorkezdési értesítések megjelenítéséhez és a mentett műsorkeresések új találatainak jelzéséhez az alkalmazásnak futnia kell. A műsorkezdési értesítések és a keresési találatok jelzése nem ébreszti fel az alvó számítógépet. Az ütemezett felvételekhez Windows alatt külön engedélyezhető az ébresztés; feltételeit az Ütemezett felvételek című szakasz ismerteti.

A Nézet > Mentett műsorkeresések… paranccsal legfeljebb 30 keresést tárolhat. A keresés a műsorcímekre és igény szerint a leírásokra is kiterjed. Hatókörét az összes csatornára, a főablakban kijelölt csatornára vagy egy elnevezett kedvenclistára állíthatja be. Kedvenclista kiválasztásakor a program az akkor hozzá tartozó csatornákat jegyzi meg; a későbbi listamódosításokat nem követi automatikusan. A program a műsorújság importálása után, valamint 15 percenként átvizsgálja a következő 14 nap műsorait. Keresésenként legfeljebb 500 találatot jelenít meg; ennél több egyezés esetén pontosítsa a keresőkifejezést. Az új találatok bemondását az Automatikus bemondások beállításai szabályozzák. A találatokhoz műsorkezdési értesítést kérhet, illetve felvételt ütemezhet.

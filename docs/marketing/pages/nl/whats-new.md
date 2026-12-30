---
title: Wat is er nieuw
description: Wat er nieuw is in Zcenery, de gratis lichttafel, elke week in gewone woorden.
---
# Wat is er nieuw

Elke week het nieuwe in Zcenery in gewone woorden, de nieuwste week bovenaan. Alles hier is gebouwd en slaagt voor onze automatische tests. Wat *binnenkort* heet, is nog niet klaar. De faderwing werkt in de software maar is nog niet op echte hardware getest: dat volgt als de onderdelen er zijn. Nieuw hier? Begin bij [Aan de slag](start.html).

## Week van 28 december 2026 tot 3 januari 2027

### Studio 0.2.8

- **Maak een scène op één scherm.** Links staan de lampen, rechts hun kleur, positie of effect. **New scene** begint er een, een klik op het plaatje van een scène bewerkt hem, en **Save and next** gaat door met de volgende. Een lamp die een kleur krijgt, gaat vanzelf aan.
- **Maak je eigen effecten.** Bouw een effect uit maximaal 16 stappen. Per stap kies je de positie, kleur, helderheid of zoom, en op de pijl tussen twee stappen hoe de lampen daar komen. Richt bewegende lampen door hun bundel over het 3D-podium te slepen, en bewaar de positie of het hele effect voor later. Nog niet op echte lampen gedraaid.
- **Tik per effect.** Elk effect kan zijn eigen beat houden, dus een strobe kan een andere beat volgen dan een golf.
- **Zie een scène voordat je hem speelt.** Klik op een scène in de line-up en hij staat op het 3D-podium. Je echte lampen blijven zoals ze zijn.
- **Een line-up die makkelijker leest.** Scènebalken hebben de kleur van de scène, met één knop vult het gekozen nummer het scherm, en een balk die je sleept zegt waar hij terechtkomt.
- **Een realistisch 3D-podium.** Gedetailleerde mensen, trussen en lampen, zachte schaduwen en bundels in de haze, in Studio en in Zcenery Live. Studio kiest een kwaliteit die bij je videokaart past; zonder videokaart krijg je de eenvoudige tekening.
- **Iconen op elke stap,** en een groen vinkje als een stap klaar is. Op een klein scherm tonen de stappen alleen hun icoon.
- **Studio rust uit** als er niets beweegt, en vraagt dan veel minder van je computer.
- **Je eigen groepsnamen** in scènes: een scène noemt de groep die jij maakte, niet een automatische met dezelfde lampen.

### Zcenery Live

- **Ook als Windows-programma.** De installer van Studio brengt Zcenery Live nu mee. **Play live** in Studio opent je show erin, en het heeft ook een eigen regel in het Startmenu. Nog niet geprobeerd met een echte DMX-interface of een tweede monitor, dus de USB-stick blijft de veiligste manier om een show te spelen.
- **Na een crash gaat het nummer verder waar de muziek is.** Live telt de tijd dat het weg was mee en haalt de gemiste scènes in. Getest op Linux; nog niet op Windows of vanaf de USB-stick.

## Week van 21 tot 27 december 2026

### De lichttafel

- **Begin met een Behringer X-Touch (0.2.5).** De goedkope manier om te beginnen: de 8 motorfaders van de X-Touch of X-Touch Compact spelen de scènes van het nummer en de hoofdfader is de master. SELECT, SOLO en MUTE zijn Go, Flash en Terug, ◀◀ ▶▶ wisselen van nummer en BANK van pagina. De Compact moet in Mackie Control-modus (houd de eerste SELECT-toets ingedrukt bij het aanzetten). De Zcenery-wing is de upgrade, en wint als ze allebei zijn aangesloten. Tot nu toe getest met een gesimuleerde X-Touch.

### Studio 0.2.7

- **14 echte lampen ingebouwd.** De bibliotheek begint met echte lampen van Showtec, Chauvet DJ, Martin, Eurolite, Robe, cameo, ETC en Stairville: zes moving heads, zes vaste lampen en twee effecten. Ze werken offline. De algemene lampen zijn weggevouwen onder Generic.
- **Real fixture:** kies op de kaart van een algemene lamp welke echte lamp het moet zijn. Selecteer er eerst meer en ze veranderen allemaal tegelijk, met één keer ongedaan maken.
- **Echte lampen in de voorbeelden:** de voorbeeldshows Koningsdag en Polderpop gebruiken nu echte lampen, met dezelfde plekken, scènes en line-up.
- **Verwijder het zoals jij wilt.** Druk op Delete, klik met rechts, of klik op de rode prullenbak: elke verwijderknop in Studio is nu dezelfde prullenbak. Ctrl+Z haalt het terug.
- **In this show:** een lijst met elke lamp in je show, bovenaan de bibliotheekkolom. Klik er een aan om hem op het podium te selecteren, Ctrl+klik om er meer bij te nemen.
- **DMX-modi:** de kaart van een echte lamp heeft een lijst DMX mode. Verander één lamp of meerdere tegelijk, en je scènes blijven staan.
- **Lampen zonder motoren richten:** kantel en draai pars en andere vaste lampen in Scenery, één of meerdere tegelijk. De 3D-bundel volgt.
- **Dubbelklik om te hernoemen:** lampen, decorstukken, artiesten, nummers, scènes en groepen.

### Studio 0.2.6

- **2.301 armaturen online, zonder account.** Armaturen online zoeken zoekt nu in de Open Fixture Library en de QLC+-armatuurbibliotheek: 2.301 armaturen van 217 merken. Blader per merk of per soort lamp (moving heads, LED-pars, lasers, strobes en meer). Log in bij GDTF Share voor ook de eigen bestanden van de makers.
- **Geen rolvraag meer.** Studio opent meteen op zijn startpagina, met dezelfde zes stappen voor iedereen.
- **Verbeteringen uit onze eigen klanttest:** een kleinere zaal maakt het podium kleiner, onderdelen sluiten strak aan tegen een muur, een truss toont zijn hoogtepunt, en het werklicht verlicht de vloer.

### Simpeler

- **Minder om te leren:** wat je kunt missen is eruit. Studio importeert geen dj-playlists, patchlijsten of audiobestanden meer, neemt het 3D-podium niet meer op als video en voegt het werk van twee mensen niet meer samen. De geschiedenis van elke keer opslaan blijft.
- **Eén manier om met de muziek mee te gaan: Tik.** Tik mee en elk effect, elke special en elk nummer volgt. Het volgen van de geluidsingang, MIDI-klok en timecode is eruit. Een scène die op timecode begon, wacht nu op Go.
- **Een eenvoudig schermtoetsenbord:** letters, cijfers en symbolen, zonder emoji en woordsuggesties.

### De website

- **De code is open:** de broncode van Zcenery staat nu openbaar op [GitHub](https://github.com/ta100rik/Zcenery).
- **Prijs en onderdelen:** de configurator lijkt nu op de homepagina, en de volgende pagina toont de open prijs van je tafel, regel voor regel, met de onderdelenlijst. Bestellen komt later.

## Week van 14 tot 20 december 2026

### Zcenery Studio: de show thuis voorbereiden

- **Een startpagina** in plaats van een pop-up: begin een nieuwe show, open een recente, probeer een voorbeeldshow of begin met een van je zaalsjablonen.
- **Zaalsjablonen:** bewaar de rig van een zaal één keer, en de volgende show daar begin je met één klik.
- **Echte 3D-armaturen:** elk soort armatuur heeft een eigen model, en een moving head draait en kantelt op het 3D-podium. Draai of verschuif een armatuur met zijn grepen.
- **Armaturen online zoeken:** zoek in de Open Fixture Library en in de eigen GDTF-bestanden van de makers op GDTF Share, of importeer zelf een .gdtf-bestand. Alleen in Studio: de lichttafel blijft offline.
- **Zie wat er veranderd is** sinds de vorige USB-stick, voordat Studio een nieuwe schrijft.
- **Voorgestelde scènes:** Studio stelt voor elk nummer een eerste scène voor uit de BPM en een energie die je kiest. Show › Scènes voorstellen vult elk nummer dat er nog geen heeft; lasers blijven altijd uit.
- **Notities voor de operator:** schrijf notities bij een nummer, zoals "blinders op de drop". De lichttafel toont ze zolang het nummer speelt.
- **Lengte en BPM van nummers** uit de audiobestanden van de dj: sleep ze op Studio. *Weer verwijderd op 24 december.*
- **Neem een dj-set mee:** importeer een playlist uit rekordbox, Traktor, Serato of VirtualDJ en elke track wordt een nummer in de line-up. *Weer verwijderd op 24 december.*
- **Geschiedenis van ongedaan maken:** zie je laatste stappen en klik er een om ernaar terug te gaan.
- **Stroomwaarschuwingen:** de lijst Problemen zegt het als een groep zijn zekering zou laten springen.
- **De bibliotheek** zit nu in Studio: vind zalen, artiesten en scènes, en deel je eigen.
- **Wie veranderde wat:** elke keer opslaan wordt ondertekend, dus je kunt terug naar elke versie en het werk van twee mensen per scène samenvoegen. *Samenvoegen is weer verwijderd op 24 december.*
- **Effecten in Studio-scènes:** op pagina 4 Effecten van de scène-editor, Vorm op een groep: kies een groep, een vorm, hoe hij beweegt, de tellen en de grootte, en dan Toevoegen aan scène. De 3D-weergave speelt hem meteen af en Bewaren houdt hem in de scène.
- **Rook en haze in Studio:** stel de Rook- en hazetimer van een nummer in bij het nummer (seconden aan, seconden uit, sterkte); Studio toont de minuten op vol per uur. Bij het evenement staat een Grens voor rook en haze, standaard uit, van 1 tot 60 minuten.
- **Zcenery Live in één klik:** als Studio een USB-stick schrijft, haalt hij zelf de nieuwste Zcenery Live (de consolesoftware) op en controleert hem.
- **Een rustiger Studio:** de line-up en het gereedschap staan onder het 3D-podium en verschijnen alleen als je ze nodig hebt; Problemen is een badge in de statusbalk, en de opdrachtregel verschijnt alleen terwijl je typt.
- **Binnenkort: een Raspberry Pi 5 instellen (wordt getest).** De knop zit al in Studio: zodra een release het Pi-image heeft, downloadt Studio het en schrijft hij de SD-kaart voor je. Geen ander programma nodig.
- **Vrije 3D-handvatten (Studio 0.2.3).** Draai elk onderdeel in elke richting, maak het groter of kleiner door te slepen, en zet dingen bovenop een podiumdeel.
- **Meerdere tegelijk ophangen (Studio 0.2.3).** Voeg meerdere van hetzelfde armatuur in één keer toe: Studio verdeelt ze gelijk over de truss, geeft ze DMX-adressen achter elkaar en kan er meteen een groep van maken. De stap Armaturen op de lichttafel kan het ook.
- **Groepen en een bibliotheekschakelaar (Studio 0.2.3).** Maak en benoem je eigen groepen in Studio voor Zcenery Live, en schakel de armaturenbibliotheek tussen Algemeen en Online.
- **Een eigen naam, kleur en notities per armatuur (Studio 0.2.3).** Zcenery Live toont ze ook. Studio importeert ook een <b>.json</b>-bestand uit de Open Fixture Library dat je erop sleept, naast <b>.gdtf</b>.
- Studio draait op Mac, Windows, Linux en de Raspberry Pi 4 of 5.
- **Updates:** Studio zoekt zelf naar een nieuwe versie en installeert die pas als jij ja zegt. Elke update is ondertekend met onze eigen releasesleutel.

### De lichttafel

- **Terug na een stroomstoring:** na een crash of stroomstoring gaat de lichttafel verder waar de show was: het nummer, de scène en de faders.
- **Back-ups van je shows:** bij elke start komt er een kopie van je shows op de stick, en de laatste 10 blijven bewaard.
- **Herstellen:** tot 10 seconden na de start van de lichttafel opent een knop Herstellen een eerdere back-up of versie van je show in plaats van de laatste.
- **Schermen instellen:** wissel je schermen om, of kies bij welk scherm het touchpaneel hoort.
- **RDM-armaturen vinden:** op een lijn van een DMX USB Pro zet de lichttafel de gevonden armaturen op een rij, patcht de nieuwe en wijst adressen aan die botsen; met één tik zet je een armatuur op een vrij adres. Tot nu toe getest op een gesimuleerde lijn.
- **Gezondheid armaturen:** tijdens de show vraagt de lichttafel RDM-armaturen naar fouten, temperatuur en lampuren, en merkt hij het als er een niet meer antwoordt. Een ⚠-knopje in de bovenbalk opent de lijst. Niets daarin stopt de show. Tot nu toe getest op een gesimuleerde lijn.
- **Timecode volgt de backingtrack:** met LTC op de audio-ingang springt de lichttafel zelf naar het juiste nummer en de juiste cue. Valt het signaal weg, dan loopt de klok nog 10 seconden door, stopt dan, en ga je met de hand verder; timecode neemt het weer over zodra hij terug is. *Weer verwijderd op 24 december.*
- **Timers voor rook en haze:** elk nummer kan rook of haze op vaste tijden aan- en uitzetten, op de sterkte die je kiest. Met een grens per uur houd je de zaal helder (standaard is er geen). Rook en haze stoppen vanzelf bij blackout, aan het eind van de show, boven een ingestelde grens en als de lichttafel afsluit of opnieuw start.
- **Kopieer een hele truss (Studio 0.2.5).** Selecteer een truss, druk op Ctrl+C en Ctrl+V (of gebruik het menu Edit): de kopie komt met zijn armaturen en nieuwe DMX-adressen, op een vrije plek ernaast.
- **Showklok:** scherm 2 toont de tijd, wat er over is van het nummer en de set, en het volgende nummer.
- **Paletten in Live:** grote knoppen voor kleur en positie.
- **Paletten en groepen met touch (0.2.5).** Live › Paletten krijgt grote groepsknoppen en de knoppen "+ Store colour" en "+ Store position", zodat het zonder toetsenbord werkt. Groepen die je in Studio een naam geeft, staan daar ook.
- **Effecten in Live:** kies een groep, een vorm (chase, sinusgolf, waaier of willekeurig), een snelheid in tellen die het tempo volgt, en een grootte. Meerdere effecten kunnen tegelijk lopen.
- **Volgt het tempo van de DJ:** sluit een DJ-mixer, een controller of een USB-MIDI-kabel aan en de tafel volgt zijn MIDI-klok. Die gaat voor Tap en Volg de muziek, en stopt de klok, dan blijft het laatste tempo staan. Het Tap-vlak toont MIDI en de BPM. *Weer verwijderd op 24 december.*
- **Sneller opstarten.**
- **Zelftest op de Raspberry Pi** (Pi-image, wordt getest): bij de eerste start controleert de Pi zijn schermen, DMX-interface en touchpaneel, en zegt hij wat er ontbreekt.
- **Updates vanaf een USB-stick:** installeer een ondertekende update vanaf een USB-stick. Start de nieuwe versie niet, dan gaat de lichttafel terug naar de oude.

### De faderwing (software)

- **Hij werkt met de lichttafel:** hij leert de volgorde van zijn modules als je op elke module op Go drukt.
- **Een testpagina voor bouwers** die elke motor beweegt, elke toets laat oplichten en elke fader laat zien.
- **Geen sprongen:** een fader met een kapotte motor laat het licht nooit verspringen. Hij neemt pas over als je hand hem naar het niveau brengt.
- **Firmware bijwerken vanaf de lichttafel** via USB, geen computer nodig.

### Deze website

- **In het Nederlands:** de hele site, ook de juridische pagina's.
- **[Aan de slag](start.html):** van Studio installeren tot de show op de lichttafel draait.
- **Echte schermafbeeldingen van Studio** op de homepage.
- **Download Studio voor Windows** vanaf de homepage. Windows kan de eerste keer waarschuwen: het beta-installatiebestand is nog niet ondertekend.
- **Deel je lichttafel:** met de knop Copy link in de configurator opent iedereen dezelfde lichttafel en onderdelenlijst.

---
title: Aan de slag
description: Van Zcenery Studio installeren tot je show op de lichttafel draait, in acht stappen. Ongeveer een uur voor een eerste kleine show.
---
# Aan de slag

Van Zcenery Studio installeren tot je show op de lichttafel draait, in acht stappen. Reken op ongeveer een uur voor een eerste kleine show.

**Wat je nodig hebt**

- Een computer voor Studio: een Mac, een Windows- of Linux-pc, of een Raspberry Pi 4 of 5.
- Een 64-bit laptop met Intel of AMD voor de lichttafel. Er wordt niets op geïnstalleerd.
- Een USB-stick van 8 GB of meer. Alles wat erop staat wordt gewist.
- Je lampen, en een manier om DMX te sturen: een Enttec DMX USB Pro, een Art-Net- of sACN-node, of de eigen DMX-poort van de lichttafel.

## 1. Installeer Zcenery Studio

Studio draait op Macs met Intel en Apple Silicon (.dmg), Windows (setup .exe), Linux (.deb of AppImage) en de Raspberry Pi 4 of 5 (arm64 .deb). Op Windows [download je Studio voor Windows](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe). Voor de andere systemen krijgen bètatesters de installers tijdens de bèta van ons: [mail ons](help.html#mail) om mee te doen.

De bèta-installers zijn nog niet ondertekend, dus de eerste keer zie je een waarschuwing. **Mac:** open Studio één keer, ga dan naar Systeeminstellingen › Privacy en beveiliging en klik op **Open toch**. **Windows:** klik bij "Windows heeft uw pc beschermd" op **Meer informatie** en dan op **Toch uitvoeren**.

## 2. Open Studio

Studio opent op zijn startpagina: begin een nieuwe show, open er een, of kies een recente show, een van je zaalsjablonen of een voorbeeldshow. Met Bestand › Nieuwe show of voorbeeld… kom je er weer. De werkbalk toont de zes stappen naar een klare show: Stage, Fixtures, DMX patch, Line-up, Scenes en Check. Elke stap krijgt een vinkje als je show hem heeft.

![De startpagina van Studio: Nieuwe show, Een show openen, recente shows en voorbeeldshows.]({up}assets/showcase/s02-start-028.jpg?v=20261228)

## Probeer het: je eerste set in 10 minuten

Nog nooit een rig gebouwd? Volg deze stappen met precies deze maten, en je hebt een klein podium met zes echte lampen en je eerste scène. Je scherm ziet er net zo uit als de plaatjes, en de roze kaders laten zien waar je klikt.

**1. Kies de zaal.** Klik op **New show**. Je krijgt een lege vloer. Klik onder **1 Room** op **Small 10×6×4 m**: een zaal van 10 m breed, 6 m diep en 4 m hoog.

![Studio met een nieuwe, lege show: de kaart Room met breedte 10.00 m, diepte 6.00 m en hoogte 4.00 m, en Small 10×6×4 m gekozen. Links de bibliotheek met In this show, Set pieces en de echte lampen.]({up}assets/start/01-room-028.jpg?v=20261228)

**2. Zet een podium neer.** Klik op **Next** en dan in de bibliotheek onder **Set pieces** op **Stage deck**. Studio laat nu vier aanzichten zien: 3D, Top, Front en Side. Klik in het midden van het Top-aanzicht: daar komt een podiumdeel van 4 × 2 m en 0,5 m hoog.

![De vier aanzichten Top, Front, Side en 3D met een podiumdeel van 4 bij 2 m, en zijn kaart met X, Z, breedte, diepte en hoogte.]({up}assets/start/02-deck-028.jpg?v=20261228)

**3. Hang een truss op.** Klik in de bibliotheek op **Truss** en klik dan in het Top-aanzicht net achter het podium. Er komt een truss van 6 m. Studio waarschuwt *Truss goes through the roof*: hij is 5 m hoog en de zaal maar 4 m. Klik op **−** naast Height tot er **3.00 m** staat.

![Een truss van 6 m achter het podium op 3.00 m hoogte, in de aanzichten Top, Front en Side, met zijn kaart: lengte 6.00 m en hoogte 3.00 m.]({up}assets/start/03-truss-028.jpg?v=20261228)

**4. Hang vier echte lampen tegelijk.** Zet **At once** met **+** op **4** en laat **Make them a group** aan. Typ **SlimPAR** in het zoekvak bovenaan de bibliotheek en klik onder **Static** op **Chauvet DJ SlimPAR Pro QZ12**. De truss is nog geselecteerd, dus de lampen hangen er meteen aan. Studio verdeelt de vier pars netjes, geeft elk het volgende vrije DMX-adres en kent alle zes kanalen van deze lamp.

![De bibliotheek met SlimPAR in het zoekvak, At once op 4, Make them a group aangevinkt, en de Chauvet DJ SlimPAR Pro QZ12 onder Static.]({up}assets/start/04-at-once-028.jpg?v=20261228)

**5. Geef de groep een naam.** Studio vraagt om een naam voor de groep. Typ **Back pars** en klik op **Save**. Op de console pak je deze vier dan met één knop. De vier pars staan nu bovenaan de bibliotheek in **In this show**, elk met een eigen prullenbak.

![Het venster Rename met de naam Back pars. Links staan in In this show de vier SlimPAR Pro QZ12 pars.]({up}assets/start/05-group-028.jpg?v=20261228)

**6. Zet een voortruss met twee moving heads neer.** Klik weer op **Truss** en klik vóór het podium, zodat Z op **2.00 m** staat, en zet ook deze Height op **3.00 m**. Zet **At once** op **2**, zoek **Phantom 50** en klik onder **Moving heads** op **Showtec Phantom 50 LED Spot**: aan elk eind één. Noem ze **Front spots**. Tip: met de knop met vier vierkantjes boven het 3D-beeld krijg je één groot 3D-beeld.

![Eén groot 3D-beeld: de achtertruss met de vier SlimPAR pars en de voortruss met aan beide einden een Phantom 50 LED Spot, boven het podium. In this show toont alle zes lampen.]({up}assets/start/06-front-truss-028.jpg?v=20261228)

**7. Maak je eerste scène.** Klik bovenaan op **2 Build**, klik in de line-up op **Song 1** en dan op **New scene**. Klik links onder **Own** op **Back pars** en rechts op **Blue**: de vier pars gaan blauw aan. Klik dan op **Front spots** en op **White**.

![De scène-editor: links de groepen met Back pars gekozen, rechts de kleurencirkel en de kleuren Red tot White met Blue gekozen, en rechtsboven Save scene. Op het 3D-podium zijn de vier pars blauw.]({up}assets/start/07-colour-028.jpg?v=20261228)

**8. Bewaar hem.** Klik rechtsboven in de editor op **Save scene**. *Scene 1* staat nu in het nummer, en elke stap in de werkbalk heeft een groen vinkje. Studio heeft Artist 1 en Song 1 al voor je neergezet: klik erop om ze echte namen en tijden te geven.

![De line-up met New show, Artist 1, Song 1 en Scene 1, en de kaart van Scene 1. Elke stap in de werkbalk heeft een vinkje en de statusbalk zegt No problems.]({up}assets/start/08-scene-028.jpg?v=20261228)

**9. Kijk zoals het publiek.** Klik rechtsboven op het podium op **Audience**: je staat in de zaal en ziet de blauwe bundels. Maak nu met **New scene** een tweede scène voor het refrein, of zet meer nummers neer.

![Het 3D-podium vanuit het publiek: de achtertruss met vier blauwe bundels van de SlimPAR pars, tussen de twee poten van de truss.]({up}assets/start/09-audience-028.jpg?v=20261228)

## 3. Bouw het podium

In **1 Decor** bouw je de zaal: eerst de ruimte in meters, dan de truss en het decor, dan de armaturen uit de Open Fixture Library. Elke armatuur krijgt het volgende vrije DMX-adres en een eigen 3D-model; selecteer er een om hem met zijn grepen te draaien of langs zijn truss te schuiven. Staat een armatuur er niet tussen? **Bibliotheek › Armaturen online zoeken** zoekt in 2.301 armaturen van 217 merken uit de Open Fixture Library en de QLC+-armatuurbibliotheek, zonder account: typ een naam, of blader per merk of per soort lamp. Log in bij GDTF Share voor ook de eigen GDTF-bestanden van de makers, of importeer zelf een **.gdtf**-bestand.

Werk je vaker in dezelfde zaal? **Bestand › Bewaren als zaalsjabloon…** bewaart de rig, en de volgende show daar begin je met één klik op de startpagina. Geen tijd om te bouwen? Open een voorbeeldshow of haal een zaal uit het menu Bibliotheek.

![Studio in 1 Scenery: de zaal, trussen en armaturen op het 3D-podium, links de lijst In this show met elke lamp, en eronder de kaart Room met breedte, diepte en hoogte.]({up}assets/showcase/s03-scenery-028.jpg?v=20261228)

## 4. Zet de line-up neer

Voeg de artiesten toe met hun tijden, en de nummers per artiest.

## 5. Maak de scènes

In **2 Bouwen** kies je een nummer en klik je op **New scene**. Kies links de lampen, geef ze rechts een kleur, een positie of een effect, en klik op **Save scene**, of op **Save and next** om meteen door te gaan met de volgende. Een scène veranderen? Klik op zijn plaatje. Scènes worden per groep bewaard, dus ze werken in elke zaal. Weet je niet waar je moet beginnen? Kies op de kaart van een nummer een energie (Rustig, Midden of High) voor een voorgestelde eerste scène, of gebruik **Show › Scènes voorstellen voor nummers zonder scènes** voor elk leeg nummer. Lasers, hazers, strobes en blinders blijven met rust. Het notitievak is voor de operator: "blinders op de drop". Klik op een scène in de line-up en het 3D-podium laat hem zien.

![Studio in Bouwen: een scène gekozen in de line-up, zijn kaart naast de tijdlijn, en de scène op het 3D-podium erboven.]({up}assets/showcase/s07-build-028.jpg?v=20261228)

![Een scène bewerken in Studio: links de lampen, rechts de kleurencirkel, de kleuren en de helderheid, en het 3D-podium in roze.]({up}assets/showcase/s09-colour-028.jpg?v=20261228)

Kijk ook even bij **Stroom &amp; DMX**: daar zie je de watts en ampères per groep, en het wordt rood waar een zekering eruit zou slaan.

## 6. Kijk naar de problemen

De badge **Problemen** in de statusbalk onderin (*Geen problemen* als alles goed is) opent de lijst die DMX-kanalen aan die elkaar overlappen, armaturen voorbij kanaal 512 en nummers zonder scènes, en waarschuwt als een groep met alles vol zijn zekering zou laten springen of boven 80 % ervan komt. Klik op een probleem om erheen te gaan. Staat er *Geen problemen: deze show is klaar voor een USB-stick*, dan ben je klaar.

## 7. Schrijf de USB-stick

Steek de USB-stick erin en klik in de werkbalk van Studio op **Set up Zcenery Live…** en laat **Computer: USB stick** aan. Klik bij stap 2, *Zcenery Live, de consolesoftware*, op **Zcenery Live downloaden**: Studio haalt de nieuwste versie op, controleert hem en bewaart hem voor je volgende stick. Studio toont alleen USB-sticks, nooit de schijf waar je computer op draait, en vraagt je de naam van de stick en het wachtwoord van je computer te typen.

De eerste stap laat zien wat er veranderd is sinds de show op de stick, of sinds de vorige stick die Studio schreef: armaturen, de patch, het podium en de line-up tot elke scène. Daarna bewaart Studio een kopie van de shows die al op de stick staan, schrijft het image, leest elke byte terug, en zet je show in de map **shows** op de stick.

![Het venster Set up Zcenery Live: Computer: USB stick of Raspberry Pi 5: SD card, dan 1 de show, 2 Zcenery Live, de consolesoftware, met Download Zcenery Live, 3 de USB-stick, en Write the stick.]({up}assets/start/10-setup-live-028.jpg?v=20261228)

## 8. Start de lichttafel en speel

**Met de USB-stick**, de veiligste manier om een show te spelen:

1. Steek de stick in de laptop van de lichttafel en start hem vanaf de stick: kies de stick in het opstartmenu (vaak F12, F9 of Esc). Weigert hij, zet dan Secure Boot uit.
2. Zcenery start meteen in de lichttafel. Tik op **Een show openen** en kies je show op de stick.
3. Sluit je lampen aan: open **Instellingen › DMX-uitgangen** om je USB-interface te zoeken, of zet Art-Net of sACN aan.
4. Ga naar **3 Live** en kies het eerste nummer: de scènes staan op de faders. Druk op **Go** (of spatie) voor de volgende scène, en op de toets voor het volgende nummer als het nummer klaar is.

![Zcenery Live, scherm 2: de scènes van het nummer op de faders, de grote Tap, en de klok met de tijd, rest van het nummer, rest van de set en het volgende nummer.]({up}assets/showcase/l05-faders-028.jpg?v=20261228)

**Op de Windows-computer waar Studio op staat:** klik in de werkbalk van Studio op **Play live**. Je show opent in Zcenery Live, een eigen programma, en Studio wacht tot je het sluit. Zet voor een show Windows Update op pauze, zet Niet storen aan en sluit de lader aan. Spelen op Windows is nieuw en heeft nog niet met een echte DMX-interface of een tweede monitor gedraaid: probeer het eerst met je eigen lampen.

Iets veranderd op de lichttafel tijdens de show? De wijzigingen gaan op de stick mee terug, en Studio laat zien wie wat veranderde.

Kom je ergens niet uit? Lees de [FAQ](index.html#faq), kijk bij [Hulp](help.html) of [vertel ons wat niet werkt](help.html#mail): zo wordt Zcenery beter.

*De schermafbeeldingen tonen Studio in het Engels; in Studio kies je Nederlands bij Instellingen › Taal.*

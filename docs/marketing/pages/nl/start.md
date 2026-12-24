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

## 2. Vertel Studio wie je bent

Bij de eerste start vraagt Studio of je DJ of artiest bent, evenement- of festivalmaker, zaaltechnicus of lichtontwerper. De werkbalk laat dan de stappen naar een klare show voor jouw rol zien, en elke stap wordt groen als hij af is. Je rol pas je later aan in Beeld › Rol.

![Studio vraagt: Wie ben je? DJ of artiest, evenement- of festivalmaker, zaaltechnicus of lichtontwerper.]({up}assets/showcase/s01-role.jpg?v=20261224)

Daarna opent Studio op zijn startpagina: begin een nieuwe show, open er een, of kies een recente show, een van je zaalsjablonen of een voorbeeldshow. Met Bestand › Nieuwe show of voorbeeld… kom je er weer.

![De startpagina van Studio: Nieuwe show, Een show openen, recente shows en voorbeeldshows.]({up}assets/showcase/s02-start.jpg?v=20261224)

## 3. Bouw het podium

In **1 Decor** bouw je de zaal: eerst de ruimte in meters, dan de truss en het decor, dan de armaturen uit de Open Fixture Library. Elke armatuur krijgt het volgende vrije DMX-adres en een eigen 3D-model; selecteer er een om hem met zijn grepen te draaien of langs zijn truss te schuiven. Staat een armatuur er niet tussen? **Bibliotheek › Armaturen online zoeken** zoekt in de Open Fixture Library en in de eigen GDTF-bestanden van de makers op GDTF Share, of importeer zelf een **.gdtf**-bestand.

Werk je vaker in dezelfde zaal? **Bestand › Bewaren als zaalsjabloon…** bewaart de rig, en de volgende show daar begin je met één klik op de startpagina. Geen tijd om te bouwen? Open een voorbeeldshow of haal een zaal uit het menu Bibliotheek.

![Studio in 1 Scenery: de zaal, trussen en armaturen op het 3D-podium, links de bibliotheek met decorstukken en armaturen, en eronder de kaart Room met breedte, diepte en hoogte.]({up}assets/showcase/s03-scenery.jpg?v=20261224)

## 4. Zet de line-up neer

Voeg de artiesten toe met hun tijden, en de nummers per artiest.

## 5. Maak de scènes

In **2 Bouwen** kies je een nummer, selecteer je armaturen per groep, geef je ze een kleur, een positie of een effect, en sla je de scène op. Scènes worden per groep bewaard, dus ze werken in elke zaal. Weet je niet waar je moet beginnen? Kies onder de notities van een nummer een energie (Rustig, Midden of High) en druk op + voor een voorgestelde eerste scène, of gebruik **Show › Scènes voorstellen voor nummers zonder scènes** voor elk leeg nummer. Lasers, hazers, strobes en blinders blijven met rust. Het notitievak is voor de operator: "blinders op de drop". Het 3D-podium laat elke scène zien zoals hij er straks uitziet.

![Studio in Bouwen: het 3D-podium bovenaan, en de line-up eronder met de artiesten, nummers en scènes op een tijdlijn.]({up}assets/showcase/s07-build.jpg?v=20261224)

![Een scène bewerken in Studio: pagina 2 Colour met de ronde kleurkiezer en kleurvlakken, en het 3D-podium in roze.]({up}assets/showcase/s09-colour.jpg?v=20261224)

Kijk ook even bij **Stroom &amp; DMX**: daar zie je de watts en ampères per groep, en het wordt rood waar een zekering eruit zou slaan.

## 6. Kijk naar de problemen

De badge **Problemen** in de statusbalk onderin (*Geen problemen* als alles goed is) opent de lijst die DMX-kanalen aan die elkaar overlappen, armaturen voorbij kanaal 512 en nummers zonder scènes, en waarschuwt als een groep met alles vol zijn zekering zou laten springen of boven 80 % ervan komt. Klik op een probleem om erheen te gaan. Staat er *Geen problemen: deze show is klaar voor een USB-stick*, dan ben je klaar.

## 7. Schrijf de USB-stick

Steek de USB-stick erin en klik in de werkbalk van Studio op **Set up Zcenery Live…** en laat **Computer: USB stick** aan. Klik bij stap 2, *Zcenery Live, de consolesoftware*, op **Zcenery Live downloaden**: Studio haalt de nieuwste versie op, controleert hem en bewaart hem voor je volgende stick. Studio toont alleen USB-sticks, nooit de schijf waar je computer op draait, en vraagt je de naam van de stick en het wachtwoord van je computer te typen.

De eerste stap laat zien wat er veranderd is sinds de show op de stick, of sinds de vorige stick die Studio schreef: armaturen, de patch, het podium en de line-up tot elke scène. Daarna bewaart Studio een kopie van de shows die al op de stick staan, schrijft het image, leest elke byte terug, en zet je show in de map **shows** op de stick.

![Het venster Set up Zcenery Live: Computer: USB stick of Raspberry Pi 5: SD card, dan 1 de show, 2 Zcenery Live, de consolesoftware, met Download Zcenery Live, 3 de USB-stick, en Write the stick.]({up}assets/showcase/s15-setup-live.jpg?v=20261224)

## 8. Start de lichttafel en speel

1. Steek de stick in de laptop van de lichttafel en start hem vanaf de stick: kies de stick in het opstartmenu (vaak F12, F9 of Esc). Weigert hij, zet dan Secure Boot uit.
2. Zcenery start meteen in de lichttafel. Tik op **Een show openen** en kies je show op de stick.
3. Sluit je lampen aan: open **Instellingen › DMX-uitgangen** om je USB-interface te zoeken, of zet Art-Net of sACN aan.
4. Ga naar **3 Live** en kies het eerste nummer: de scènes staan op de faders. Druk op **Go** (of spatie) voor de volgende scène, en op de toets voor het volgende nummer als het nummer klaar is.

![Zcenery Live, scherm 2: de scènes van het nummer op de faders, de grote Tap, en de klok met de tijd, rest van het nummer, rest van de set en het volgende nummer.]({up}assets/showcase/l05-faders.jpg?v=20261224)

Iets veranderd op de lichttafel tijdens de show? De wijzigingen gaan op de stick mee terug, en Studio laat zien wie wat veranderde.

Kom je ergens niet uit? Lees de [FAQ](index.html#faq), kijk bij [Hulp](help.html) of [vertel ons wat niet werkt](help.html#mail): zo wordt Zcenery beter.

*De schermafbeeldingen tonen Studio in het Engels; in Studio kies je Nederlands bij Instellingen › Taal.*

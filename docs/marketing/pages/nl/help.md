---
title: Hulp
description: Antwoorden over Zcenery Studio, de USB-stick, DMX, updates en de faderwing. Staat het jouwe er niet bij? Mail ons.
---
# Hulp

Snelle antwoorden, gewoon hier. Staat het jouwe er niet bij? [Mail ons](#mail).

<div class="help-find"><input id="help-find" type="search" placeholder="Zoek in hulp, bv. USB, DMX, update" aria-label="Zoek in hulp" autocomplete="off"></div>

<div class="help-list" markdown="1">

<details class="help-item" markdown="1">
<summary>Hoe installeer ik Zcenery Studio?</summary>

Zcenery Studio is de gratis app waarin je je show voorbereidt en de USB-stick voor de tafel maakt.

**Windows**

1. Download **[Studio voor Windows](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe)**.
2. Start het installatiebestand. De bèta is nog niet ondertekend, dus Windows toont *"Uw pc is beveiligd door Windows"*. Klik op **Meer informatie** en dan op **Toch uitvoeren**.
3. Start Studio: hij opent op zijn startpagina met New show, Open a show en de voorbeeldshows.

**Mac, Linux en Raspberry Pi:** tijdens de bèta krijgen testers deze installers van ons. [Mail ons](#mail) om mee te doen met de bèta. Op een Mac geeft de eerste start een waarschuwing: open Studio één keer, ga dan naar **Systeeminstellingen › Privacy en beveiliging** en klik op **Open toch**.

**Wat je nodig hebt:** een Mac, een Windows- of Linux-pc, of een Raspberry Pi 4 of 5 voor Studio, en een USB-stick van 8 GB of meer voor de tafel (alles erop wordt gewist). Meer in [Aan de slag](start.html).

</details>

<details class="help-item" markdown="1">
<summary>Hoe maak ik de USB-stick voor de tafel?</summary>

De software van de tafel, **Zcenery Live**, draait vanaf een USB-stick. Studio maakt die stick voor je.

1. Steek een USB-stick van **8 GB of meer** in. Alles erop wordt gewist.
2. Klik in Studio in de werkbalk op **Set up Zcenery Live…** en laat **Computer: USB stick** aan.
3. Klik bij stap 2, *Zcenery Live, de consolesoftware*, op **Download Zcenery Live**. Studio haalt de nieuwste versie op en controleert die.
4. Kies de stick, typ de naam ervan en het wachtwoord van je computer als daarom gevraagd wordt, en klik op **Write the stick**.

Studio toont alleen USB-sticks, nooit de schijf waar je computer vanaf draait. Het leest elke byte terug om de stick te controleren en zet je show in de map **shows** op de stick.

**Lukt het niet of staat de stick er niet bij?** Probeer een andere USB-poort of stick, en zorg dat geen ander programma de stick open heeft.

</details>

<details class="help-item" markdown="1">
<summary>De laptop van de tafel start niet vanaf de USB-stick</summary>

1. Steek de stick in de laptop **voordat** je hem aanzet.
2. Open het opstartmenu terwijl hij start: vaak met **F12**, **F9** of **Esc** (op sommige laptops F2 of F10). Kies de USB-stick.
3. Weigert de laptop de stick, zet dan **Secure Boot** uit in de BIOS/UEFI-instellingen.
4. De laptop moet een 64-bit Intel- of AMD-machine zijn. Macs met Apple Silicon kunnen de tafel niet starten (Studio draait er wel op).

Zcenery start meteen de tafel. Er wordt niets op de laptop geïnstalleerd: haal de stick eruit en herstart om je gewone systeem terug te krijgen.

Start hij nog steeds niet? [Mail ons](#mail) het merk en model van de laptop.

</details>

<details class="help-item" markdown="1">
<summary>Mijn lampen reageren niet</summary>

Controleer dit op volgorde:

1. **Staat DMX aan?** Open op de tafel **Instellingen › DMX**. Kies je USB-interface (bijvoorbeeld een Enttec DMX USB Pro), of zet **Art-Net** of **sACN** aan voor een netwerknode.
2. **Kabels en stroom:** de lampen hebben stroom, en de DMX-kabel loopt van de interface naar de eerste lamp en zo van lamp naar lamp. Een terminator op de laatste lamp helpt bij lange lijnen.
3. **Adressen:** het DMX-adres op het display van elke lamp moet gelijk zijn aan het adres in Studio. De lijst **Problemen** in Studio waarschuwt voor overlappende kanalen en lampen voorbij kanaal 512.
4. **Modus:** de kanaalmodus van de lamp (bijvoorbeeld 8 of 16 kanalen) moet gelijk zijn aan die in Studio. Pas hem in Studio aan met **DMX mode** op de kaart van de lamp.
5. **Art-Net/sACN:** de laptop van de tafel en de node moeten op hetzelfde bekabelde netwerk en universe zitten.
6. **Blackout:** zorg dat blackout niet aan staat en de grandmaster omhoog staat.

Nog steeds donker? [Mail ons](#mail) het model van de lamp, de interface en een foto van het display van de lamp.

</details>

<details class="help-item" markdown="1">
<summary>Hoe selecteer, richt, hernoem of verwijder ik een lamp in Studio?</summary>

- **Selecteren:** klik op een lamp op het 3D-podium, of in de lijst **In this show** bovenaan de bibliotheekkolom. Met **Ctrl+klik** of **Shift+klik** voeg je een lamp toe of haal je hem er weer af.
- **Een lamp zonder motoren richten:** selecteer hem in **1 Scenery** en gebruik **Tilted** op zijn kaart (5° per tik) en **Turned**. Het werkt ook voor meerdere lampen tegelijk.
- **Hernoemen:** dubbelklik op een lamp, een decorstuk, een artiest, een nummer, een scène of een groep, typ de nieuwe naam en druk op Enter. Escape annuleert.
- **DMX-modus:** een echte lamp met meer dan één modus heeft een lijst **DMX mode** op zijn kaart. Kies dezelfde modus als op het display van de lamp. Je scènes blijven staan.
- **Maak een algemene lamp echt:** een algemene lamp (uit **Generic** in de bibliotheek, of uit een oudere show) heeft een lijst **Real fixture** op zijn kaart. Kies welke echte lamp het moet zijn. Selecteer er eerst meer om ze allemaal tegelijk te veranderen.
- **Verwijderen:** druk op **Delete**, klik met rechts en kies de rode prullenbak, of klik op de prullenbak in de rij van de lamp in **In this show**. **Ctrl+Z** haalt hem terug.

</details>

<details class="help-item" markdown="1">
<summary>Hoe maak of verander ik een scène?</summary>

1. Ga in Studio naar **2 Build**, klik op een nummer in de line-up en klik op **New scene**.
2. Kies links de lampen: een groep, of klik ze aan op het 3D-podium.
3. Kies rechts **Colour**, **Position** of **Effects**. Een lamp die een kleur krijgt, gaat vanzelf aan.
4. Klik op **Save scene**, of op **Save and next** om door te gaan met de volgende scène.

Een scène veranderen? Klik op zijn plaatje. Alleen bekijken? Klik hem aan in de line-up: hij staat dan op het 3D-podium, niet op je echte lampen.

**Moet een effect een andere beat volgen?** Elk effect heeft een eigen **Tap**. Zonder eigen Tap volgt het de show.

</details>

<details class="help-item" markdown="1">
<summary>Kan ik een show op Windows spelen, zonder USB-stick?</summary>

Ja, vanaf Studio 0.2.8. De installer van Studio brengt **Zcenery Live** ook mee als Windows-programma. Klik op **Play live** in de werkbalk van Studio, of start Zcenery Live vanuit het Startmenu. Studio wacht zolang Live draait, en neemt de wijzigingen over als je het sluit.

Voor een show: zet Windows Update op pauze, zet Niet storen aan, sluit andere programma's en sluit de lader aan.

Dit is nieuw: het heeft nog niet met een echte DMX-interface of een tweede monitor gedraaid. De USB-stick blijft de veiligste manier om een show te spelen.

</details>

<details class="help-item" markdown="1">
<summary>Hoe werken updates?</summary>

**Studio** kijkt zelf of er een nieuwe versie is, laat zien wat er nieuw is en installeert pas als jij ja zegt. Elke update is ondertekend door Zcenery; Studio weigert een bestand dat dat niet is.

**De tafel** gaat nooit online. Om hem bij te werken schrijf je een nieuwe USB-stick met Studio (dat downloadt de nieuwste Zcenery Live), of gebruik je een ondertekend updatebestand op een stick. Gaat een update mis, dan gaat de tafel terug naar de vorige versie.

Alle versies staan op [GitHub releases](https://github.com/ta100rik/zcenery-releases/releases).

</details>

<details class="help-item" markdown="1">
<summary>Veelgestelde vragen</summary>

**Is echt alles gratis?** Ja. Geen enkele functie zit ooit achter een licentie, een dongle of een merk hardware.

**Heb ik de wing (faderpaneel) nodig?** Nee. Een laptop, een DMX-interface of Art-Net-node en een paar lampen zijn genoeg; de faders en knoppen staan dan op het scherm.

**Welke laptop heb ik nodig?** Elke 64-bit Intel- of AMD-laptop of -pc die van USB kan starten. Een touchscreen helpt; voor touch op scherm 2 sluit je ook de USB-kabel ervan aan. Een image voor de Raspberry Pi 5 wordt getest.

**Wist het mijn laptop?** Nee. Zcenery draait vanaf de USB-stick; herstart zonder de stick en je hebt je gewone systeem terug.

**Heeft het internet nodig?** Nee. Geen account, geen cloud, geen telemetrie. De tafel gaat nooit online; hij gebruikt het netwerk alleen voor Art-Net en sACN.

**Hoe wordt Zcenery gebouwd?** Met Claude, een AI-assistent van Anthropic. Zyad beslist wat er gebouwd wordt en controleert de resultaten; een wijziging wordt pas samengevoegd als de tests slagen.

</details>

</div>

<p class="help-none" id="help-none" hidden>Niets gevonden. Mail ons hieronder.</p>

## Mail ons {#mail}

Schrijf naar **info@zcenery.nl**, in het Nederlands of Engels. Kies een onderwerp:

<div class="help-mail">
<a class="btn btn-primary" href="mailto:info@zcenery.nl?subject=Vraag">Vraag</a>
<a class="btn btn-ghost" href="mailto:info@zcenery.nl?subject=Probleem">Probleem</a>
<a class="btn btn-ghost" href="mailto:info@zcenery.nl?subject=Hardware%20of%20bestelling">Hardware of bestelling</a>
<a class="btn btn-ghost" href="mailto:privacy@zcenery.nl?subject=Privacy">Privacy</a>
</div>

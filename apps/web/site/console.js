/* Zcenery console configuration: one source for the 3D wing page (configurator.html)
   (the only place the kit list is made: CSV/PDF download on the configurator page).
   Power: ONE cable for the whole console (D49): a USB-C PD power brick into the programmer feeds every module, the screens
   and the hub, and charges the laptop over the same USB-C cable that carries the data. No mains inside the printed case.
   Data: that one USB-C cable to the laptop (the PC does most of the work); inside, modules talk to the programmer over an RS485 bus in the link cable.
   Computer (Zyad, 26 Dec 2026): the buyer picks a computer beside the wing, one inside it (in the computer module), or both.
   Prices are estimates in euros (December 2026) from docs/hardware; check before paying. */
(function (root) {
  const D = 250, HB = 62, FW = 152, PW = 230, CW = 60, KW = 76, MW = 152;   // MW: the computer module
  const SIZE = { D, HB, FW, PW, CW, KW, MW, BED: 256 };
  const LIM = { n: [0, 6], kb: [0, 4], xu: [0, 7] };   // n = 0: no console (D52): laptop + screen 2 + USB DMX

  /* the OS always needs two touchscreens: screen 1 (main) and screen 2 (above the faders) */
  const SCR = {
    t156: { n: '15.6" touchscreen 1920×1080 (portable monitor, mini-HDMI + USB-C)', short: '15.6"', lo: 90, hi: 155, face: [344, 194], house: [370, 225, 16],
      buy: 'https://www.aliexpress.com/w/wholesale-15.6-inch-portable-touch-screen-monitor.html' },
    t101: { n: '10.1" touchscreen 1280×800 (HDMI + USB touch)', short: '10.1"', lo: 65, hi: 90, face: [222, 139], house: [247, 160, 14],
      buy: 'https://www.aliexpress.com/w/wholesale-10.1-inch-hdmi-touch-screen.html' },
    /* only without a console (D53): any monitor you have, or no screen 2 (a switch at the top flips between the two screens) */
    own: { n: 'Your own monitor (HDMI, touch not needed)', short: 'your own monitor', own: 1, face: [344, 194], house: [370, 225, 16] },
    none: { n: 'No screen 2: one screen with a switch at the top', short: 'none (switch at the top)', none: 1 }
  };

  /* where the computer that runs Zcenery Live is. "both": the one in the wing plays, your own can take over with a switch */
  const COMPUTER = { own: 'your own computer beside the wing', wing: 'computer in the wing', both: 'computer in the wing + your own beside it' };
  /* the built-in computer, by size and plug: it has to fit under the computer module's sloping top and run on 12 V.
     Example that fits on paper: GMKtec G3 Plus, 114 x 106 x 42.5 mm, 12 V 3 A, 2 x HDMI, about EUR 330 with 16 GB. Not tried yet. */
  const MINI_PC = { watts: 36, lo: 320, hi: 340 };

  /* starting points: the page opens on the minimal setup */
  const PRESETS = {
    nocon: { name: 'No console', pc: 'own', n: 0, kb: 0, xu: 1, xt: 'enttec-own', s1: 'laptop', s2: 't156', eth: false, lap: false },
    minimal: { name: 'Minimal', pc: 'own', n: 1, kb: 0, xu: 0, xt: 'enttec-own', s1: 'laptop', s2: 't156', eth: false, lap: true },
    prototype: { name: 'Prototype build', pc: 'own', n: 3, kb: 0, xu: 1, xt: 'enttec-own', s1: 'laptop', s2: 't156', eth: false, lap: true }
  };

  const ext = c => c.s1 !== 'laptop';
  const keys = c => 12 * c.n + 26 + 12 * c.kb;          // 12 per fader module, 24-key pad + 2 page keys (both on the programmer), 12 per key module
  const wingPc = c => c.pc === 'wing' || c.pc === 'both';
  const ownPc = c => c.pc !== 'wing';
  const busModules = c => c.n + c.kb;                   // modules with a Pico on the RS485 bus
  const joints = c => busModules(c) + (wingPc(c) ? 1 : 0);   // the computer module only passes the bus on
  /* total width in mm, without the screens */
  const width = c => c.n ? CW + c.n * FW + c.kb * KW + (wingPc(c) ? MW : 0) + PW : 0;
  /* key LEDs (firmware/README.md): 12 WS2812B per fader module, one under each key, plus 24 under the programmer's pad; strip sold per metre at 60 LED/m */
  const leds = c => 12 * c.n + 24;
  const stripM = c => Math.ceil(leds(c) / 60);
  /* power budget in watts: charging your own laptop 65, the computer in the wing 36, each touchscreen 15, hub + Picos + LEDs 15, a fader module 20 (the firmware moves one module's motors at a time), a key module 2 */
  const watts = c => (ownPc(c) ? 65 : 0) + (wingPc(c) ? MINI_PC.watts : 0) + 15 * (1 + (ext(c) ? 1 : 0)) + 15 + 20 * c.n + 2 * c.kb;
  const brick = c => watts(c) <= 140 ? { w: 140, v: 28, lo: 45, hi: 70 } : { w: 240, v: 48, lo: 70, hi: 110 };
  /* no console: no wing, no console DMX port, so universe 1 is a USB DMX interface too */
  function fix(c) {
    const pc = COMPUTER[c.pc] ? c.pc : 'own';
    if (!c.n) return { ...c, pc: 'own', kb: 0, xu: Math.max(1, c.xu), lap: false };
    const s2 = SCR[c.s2].own || SCR[c.s2].none ? 't156' : c.s2;
    /* a computer in the wing has no screen of its own, so screen 1 is a touchscreen too */
    const s1 = wingPc({ pc }) && c.s1 === 'laptop' ? 't156' : c.s1;
    return { ...c, pc, s1, s2 };
  }
  const buyS2 = c => !SCR[c.s2].own && !SCR[c.s2].none;
  const usbDmx = c => c.n ? c.xu : Math.max(1, c.xu);
  /* DMX: the programmer (the one main part, always the rightmost module) has exactly one DMX port: universe 1.
     Every extra universe is a USB DMX interface (Enttec DMX USB Pro or Open DMX USB) plugged into the laptop. */
  const XT = { 'enttec-own': 'Enttec DMX USB Pro (I have it)', enttec: 'Enttec DMX USB Pro', opendmx: 'Open DMX USB' };
  /* parts Zyad has ordered himself (batch 1, Dec 2026): only these show a shop link on the site; the rest keep
     their buy link here for later, but the page shows no link until they are ordered and checked */
  const ORDERED = ['Motorized fader ALPS', 'TB6612FNG', 'MCP3008', 'MPR121', 'Raspberry Pi Pico', '40-pin male header', 'Micro-USB cable',
    'LM2596', 'Solid hook-up wire', 'DC jack 5.5', 'SIT65HVD08P'];
  const AE = q => 'https://www.aliexpress.com/w/wholesale-' + q + '.html';

  /* printed parts: [id, name, qty, [w, d, h] in mm] */
  function printed(c) {
    c = fix(c);
    if (!c.n) return [['scr', 'Screen 2 housing, front + back', buyS2(c) ? 2 : 0, (SCR[c.s2].house || [0, 0, 0])], ['stand', 'Screen 2 stand leg', buyS2(c) ? 2 : 0, [30, 140, 60]],
      ['scr1', 'Screen 1 housing, front + back', ext(c) ? 2 : 0, SCR[ext(c) ? c.s1 : 't156'].house], ['stand1', 'Screen 1 stand leg', ext(c) ? 2 : 0, [30, 140, 60]], ['laptop', 'Your laptop (not printed)', 0, [0, 0, 0]]];
    const s1 = ext(c) ? c.s1 : 't156';
    return [
      ['fshell', 'Fader module tray', c.n, [FW, D, HB]], ['ftop', 'Fader module top plate', c.n, [FW, D, 4]], ['fknob', 'Fader knob', c.n * 4, [14, 10, 12]],
      ['kshell', 'Key module tray', c.kb, [KW, D, HB]], ['ktop', 'Key module top plate', c.kb, [KW, D, 4]],
      ['pshell', 'Programmer module tray', 1, [PW, D, HB]], ['ptop', 'Programmer top plate', 1, [PW, D, 4]], ['cap', 'Side cap (end cover)', 1, [CW, D, HB]],
      ['mshell', 'Computer module tray with air slots (PETG, for the heat)', wingPc(c) ? 1 : 0, [MW, D, HB]], ['mtop', 'Computer module grille (PETG)', wingPc(c) ? 1 : 0, [MW, D, 4]],
      ['key', 'Key cap (multi-colour label)', keys(c), [18, 18, 8]], ['clip', 'Snap clip (front and back of every joint)', 2 * (joints(c) + 1), [20, 40, 8]],
      ['scr', 'Screen 2 housing, front + back', 2, SCR[c.s2].house], ['stand', 'Screen 2 stand leg', 2, [30, 140, 60]],
      ['scr1', 'Screen 1 housing, front + back', ext(c) ? 2 : 0, SCR[s1].house], ['stand1', 'Screen 1 stand leg', ext(c) ? 2 : 0, [30, 140, 60]],
      ['cradle', 'Laptop cradle half', !ext(c) && c.lap ? 2 : 0, [165, 120, 40]], ['laptop', 'Your laptop (not printed)', 0, [0, 0, 0]]];
  }

  /* the USB side of the programmer: a charging hub for your own computer, a plain one for the computer in the wing, and
     with both a switch, so the faders, keys, touch and DMX always listen to exactly one computer */
  function connectionRows(c, row) {
    if (ownPc(c)) {
      row('USB-C cable to the laptop: USB 3 data + 100 W charging (5 A, e-marked), 1 m', 1, 8, 15, AE('usb-c-100w-usb-3.1-e-marked-cable-1m'));
      row('USB-C hub, 7 ports, 100 W PD pass-through to the laptop, inside the programmer', 1, 20, 35, AE('usb-c-hub-7-port-100w-pd-pass-through'));
    }
    if (wingPc(c)) row('USB 3 hub, 7 ports, 5 V powered, inside the programmer (faders, keys, touch and DMX)', 1, 12, 25, AE('usb-3.0-hub-7-port-powered'));
    if (c.pc === 'both') row('USB 3 switch, 2 computers, with a button (which computer has the wing)', 1, 25, 40, AE('usb-3.0-switch-2-computers'));
    if (c.eth && !wingPc(c)) row('USB 3 → gigabit Ethernet adapter (RTL8153)', 1, 5, 16, AE('rtl8153-usb-3.0-gigabit-ethernet'));
    const sockets = ownPc(c) ? ['USB-C', 'HDMI', 'USB-A'] : ['USB-A'];
    if (c.eth && !wingPc(c)) sockets.push('RJ45');
    row('Panel-mount cables: ' + sockets.join(', '), sockets.length, 3, 5, AE('panel-mount-extension-cable'));
  }
  /* the computer module: a mini PC in its own case, on its own 12 V, so the fader motors can't pull its power down */
  function computerRows(c, row) {
    row('Mini PC, Intel N100/N150, 8 GB or more, SSD: 12 V plug, 2 × HDMI, at most 115 × 110 × 43 mm', 1, MINI_PC.lo, MINI_PC.hi, AE('n150-mini-pc-12v'));
    row('DC-DC step-down to 12 V, 5 A, input up to 55 V (only for the computer)', 1, 6, 12, AE('dc-dc-buck-48v-to-12v-5a'));
    row('DC plug 5.5 × 2.5 mm with cable (power to the computer)', 1, 1, 3, AE('dc-plug-5.5x2.5-cable'));
    row('USB 3 cable, 30 cm (computer to the programmer)', 1, 3, 6, AE('usb-3.0-cable-30cm'));
    const sockets = ['HDMI', 'HDMI', 'USB-A'].concat(c.eth ? ['RJ45'] : []);
    row('Panel-mount cables, computer module: ' + (c.eth ? '2 × HDMI, USB-A, RJ45' : '2 × HDMI, USB-A'), sockets.length, 3, 5, AE('panel-mount-extension-cable'));
  }

  /* parts to buy: quantities follow the configuration */
  function order(c) {
    c = fix(c);
    const n = c.n, k = keys(c), R = [], W = [];
    let g = '';
    const grp = x => g = x, row = (part, q, lo, hi, buy) => { if (q > 0) R.push({ g, part, q, lo: lo * q, hi: hi * q, buy, ordered: ORDERED.some(o => part.startsWith(o)) }) };
    grp('Screens');
    const sc = {};
    [ext(c) && c.s1, buyS2(c) && c.s2].filter(Boolean).forEach(t => sc[t] = (sc[t] || 0) + 1);
    Object.entries(sc).forEach(([t, q]) => row(SCR[t].n, q, SCR[t].lo, SCR[t].hi, SCR[t].buy));
    if (!n) {   // no console (D52): screen 2 plugs into the laptop; DMX only through USB interfaces
      grp('Connections');
      if (c.eth) row('USB 3 → gigabit Ethernet adapter (RTL8153)', 1, 5, 16, AE('rtl8153-usb-3.0-gigabit-ethernet'));
      grp('DMX');
      if (c.xt === 'enttec') row('Enttec DMX USB Pro (plugs into the laptop)', c.xu, 100, 135, 'https://www.enttec.com/product/dmx-usb-interfaces/dmx-usb-pro-professional-1u-usb-to-dmx512-converter/');
      if (c.xt === 'opendmx') row('Open DMX USB interface, FTDI, open source (plugs into the laptop)', c.xu, 12, 25, AE('usb-dmx512-interface-ftdi'));
      W.push(SCR[c.s2].none ? 'No console, one screen: a switch at the top flips between screen 1 and screen 2; the faders, encoders and keys are on screen 2.'
        : 'No console: the faders, encoders and keys appear on screen 2. Screen 2 plugs into the laptop' + (SCR[c.s2].own ? ' (HDMI; a mouse or the laptop screen works it if it has no touch).' : ' (HDMI + USB-C for touch and power).'));
      if (c.xu > 1) W.push(c.xu + ' USB DMX interfaces need ' + c.xu + ' free USB ports on the laptop; use a small USB hub if it has fewer.');
      W.push('Not on this list: your laptop (touch optional)' + (c.xt === 'enttec-own' ? ', your Enttec DMX USB Pro' + (c.xu > 1 ? 's' : '') : '') + ' and the filament.');
      let lo = 0, hi = 0;
      R.forEach(x => { lo += x.lo; hi += x.hi });
      return { R, W, lo, hi };
    }
    grp('Connections');
    connectionRows(c, row);
    if (wingPc(c)) {
      grp('Computer in the wing');
      computerRows(c, row);
    }
    grp('Fader modules');
    row('Motorized fader ALPS RSA0N11M9A0J (100 mm, 10 V, touch; about €13.50 delivered from AliExpress, test one before buying more)', 4 * n, 13.5, 25, AE('alps-rsa0n11m9a0j'));
    row('TB6612FNG motor driver board', 2 * n, 4.75, 4.75, 'https://www.tinytronics.nl/en/mechanics-and-actuators/motor-controllers-and-drivers/dc-motor-controllers-and-drivers/tb6612fng-easy-motor-driver');
    row('MCP3008 8-ch 10-bit ADC (DIP)', n, 4, 4.5, 'https://www.tinytronics.nl/en/components/ics-and-microcontroller-chips/ics/mcp3008-8-channel-10-bit-adc-chip-spi-16-pin-dip');
    row('MPR121 touch sensor board', n, 4, 4, 'https://www.tinytronics.nl/en/sensors/touch/mpr121-capacitive-touch-sensor-module');
    grp('Boards and module links');
    row('Raspberry Pi Pico, RP2040 (one per module, programmer, DMX)', n + c.kb + 2, 5.5, 6, 'https://www.tinytronics.nl/en/development-boards/microcontroller-boards/others/raspberry-pi-pico-rp2040');
    row('40-pin male header (two per Pico)', 2 * (n + c.kb + 2), .4, .5, 'https://www.tinytronics.nl/en/cables-and-connectors/connectors/pin-headers/male/40-pins-header-male');
    row('Micro-USB cable, 1 m (programmer and DMX Pico to the hub)', 2, 2.75, 3, 'https://www.tinytronics.nl/en/cables-and-connectors/cables-and-adapters/usb/micro-usb/goobay-72227-micro-usb-cable-1m-2.5a-zwart');
    row('Module link cable: XT30 pair (12 V) + 3-pin JST-XH (RS485 bus), ~15 cm', joints(c), 2, 4, AE('xt30-connector-pair'));
    row('SIT65HVD08P RS485 chip, 8-pin DIP, 3.3 V (bus: one per module + programmer)', busModules(c) + 1, 1.5, 1.5, 'https://www.tinytronics.nl/en/communication-and-signals/serial/rs-485/sit65hvd08p-half-duplex-rs-485-rs-422-transceiver-8-pin-dip');
    row('LM2596 step-down board, 3 A, set to 5 V (one per module)', busModules(c), 3, 3, 'https://www.tinytronics.nl/en/power/voltage-converters/buck-(step-down)-converters/dc-dc-ajustable-step-down-buck-converter-lm2596-3a');
    grp('Keys, encoders and LEDs');
    row('Mechanical key switches, 110-pack (' + k + ' keys)', Math.ceil(k / 110), 13, 17, AE('outemu-switches-110'));
    row('Blank keycaps 1u, ~110-pack', Math.ceil(k / 110), 13, 17, AE('blank-keycaps-1u'));
    row('EC11 encoder with push + knob', 6, 1.5, 2, AE('ec11-rotary-encoder-20mm-switch'));
    row('Signal diode 1N4148 (one per key, so any number of keys can be held)', 12 * n, .02, .06, AE('1n4148-diode'));
    row('WS2812B LED strip, 60 LED/m, 5 V, 1 m (' + leds(c) + ' LEDs: 12 per fader module + 24 for the programmer pad)', stripM(c), 3, 10, AE('ws2812b-60-led-1m-5v'));
    row('74AHCT125 level shifter', 1, .5, 2, 'https://www.tme.eu/en/katalog/?search=74AHCT125');
    grp('DMX');
    row('Isolated TTL ↔ RS485 module (the DMX port)', 1, 3, 5, AE('isolated-ttl-to-rs485-module'));
    row('5-pin XLR female panel socket', 1, 1.5, 4, AE('5-pin-xlr-female-panel-mount'));
    if (c.xt === 'enttec') row('Enttec DMX USB Pro (extra universe, plugs into the computer)', c.xu, 100, 135, 'https://www.enttec.com/product/dmx-usb-interfaces/dmx-usb-pro-professional-1u-usb-to-dmx512-converter/');
    if (c.xt === 'opendmx') row('Open DMX USB interface, FTDI, open source (extra universe, plugs into the computer)', c.xu, 12, 25, AE('usb-dmx512-interface-ftdi'));
    grp('Power');
    const B = brick(c);
    row('USB-C PD 3.1 power brick, ' + B.w + ' W (' + B.v + ' V): the one power cable, for about ' + watts(c) + ' W (buy from an electronics shop)', 1, B.lo, B.hi, 'https://www.tme.eu/en/katalog/usb-c-power-supplies/');
    row('USB-C power cable, 240 W (5 A, e-marked), 2 m', 1, 8, 15, AE('usb-c-240w-cable-2m'));
    row('Panel-mount USB-C socket, 5 A (power in)', 1, 2, 4, AE('usb-c-panel-mount-5a'));
    row('USB-C PD 3.1 trigger board, 28/48 V (takes the power in)', 1, 4, 9, AE('usb-c-pd-3.1-trigger-board-48v'));
    row('DC-DC step-down to 12 V, 10 A, input up to 55 V (module bus)', 1, 8, 15, AE('dc-dc-buck-48v-to-12v-10a'));
    row('12 V → 5 V step-down, 10 A or more', 1, 8, 15, AE('12v-to-5v-10a-step-down-converter'));
    if (ownPc(c)) row('USB-C PD source board, 100 W, input up to 55 V (charges the laptop through the hub)', 1, 8, 15, AE('usb-c-pd-100w-output-module'));
    row('Power switch, DC 60 V 10 A, panel mount', 1, 1, 3, AE('rocker-switch-dc-10a-panel'));
    grp('Build');
    row('Solid hook-up wire 0.33 mm², 1 m: red, black and white', 3, 1.25, 1.25, 'https://www.tinytronics.nl/en/cables-and-connectors/cables-and-adapters/prototyping-wires/loose-wires/alpha-wire-single-core-solid-ø1.5mm-0.33mm2-red-1m');
    row('DC jack 5.5 mm to screw terminal (bench power while testing a module)', 1, 1, 1, 'https://www.tinytronics.nl/en/cables-and-connectors/connectors/screw-terminals/dc-jack-female-5.5mm-to-terminal-block');
    row('Heat-set inserts, screws, wire, connectors', 1, 30, 45, AE('m3-heat-set-insert'));
    if (4 * n > 12) W.push(4 * n + ' faders: on a page change the firmware moves one module at a time, so the power brick and the first link cable stay within their limits.');
    if (c.xu > 2) W.push(c.xu + ' USB DMX interfaces need ' + c.xu + ' free USB ports on the computer; use a small USB hub at the computer if it has fewer.');
    if (wingPc(c)) W.push('The computer in the wing is a new design: the mini PC fits on paper, but we have not built it or measured its heat yet.');
    if (c.pc === 'both') W.push('Both: one button gives the faders, keys, touch and DMX to the computer in the wing or to your own. For your own, also move the HDMI cable of screen 2 to the programmer. The two do not share a show by themselves: put the same show on both.');
    const yours = { wing: 'the Zcenery Live USB stick', both: 'your own computer, the Zcenery Live USB sticks', own: 'the computer' + (ext(c) ? ' (laptop or mini PC)' : ' (your touchscreen laptop)') };
    W.push('Not on this list: ' + yours[c.pc] + (c.xt === 'enttec-own' && c.xu ? ', your Enttec DMX USB Pro' + (c.xu > 1 ? 's' : '') : '') + ' and the filament.');
    let lo = 0, hi = 0;
    R.forEach(r => { lo += r.lo; hi += r.hi });
    return { R, W, lo, hi };
  }

  function summary(c) {
    c = fix(c);
    const p = (q, w) => q + ' ' + w + (q === 1 ? '' : 's');
    if (!c.n) return ['no console: the wing is on screen 2', 'screen 1: ' + (ext(c) ? SCR[c.s1].short + ' touchscreen' : 'your laptop'), 'screen 2: ' + SCR[c.s2].short + (buyS2(c) ? ' touchscreen' : ''),
      p(c.xu, 'DMX universe') + ' (' + c.xu + ' × ' + XT[c.xt].replace(' (I have it)', '') + ' in the laptop)', c.eth ? 'Ethernet' : 'no Ethernet'].join(' · ');
    return [p(c.n, 'fader module') + ' (' + c.n * 4 + ' faders)', c.kb ? p(c.kb, 'key module') : 'no key modules', COMPUTER[c.pc],
      'screen 1: ' + (ext(c) ? SCR[c.s1].short + ' touchscreen' : 'your laptop' + (c.lap ? ' in the cradle' : '')), 'screen 2: ' + SCR[c.s2].short + ' touchscreen',
      p(1 + c.xu, 'DMX universe') + (c.xu ? ' (console port + ' + c.xu + ' × ' + XT[c.xt].replace(' (I have it)', '') + ' in the computer)' : ' (the console port)'), c.eth ? 'Ethernet' : 'no Ethernet', keys(c) + ' keys'].join(' · ');
  }

  function groups(R) {
    const G = [];
    R.forEach(r => { let x = G.find(y => y.g === r.g); if (!x) G.push(x = { g: r.g, R: [], lo: 0, hi: 0 }); x.R.push(r); x.lo += r.lo; x.hi += r.hi });
    return G;
  }
  const shop = u => { const h = new URL(u).hostname.split('.'); return h[h.length - 2] };
  const eur = v => Math.round(v), range = (a, b) => eur(a) === eur(b) ? '' + eur(a) : eur(a) + '–' + eur(b);
  /* a build as a link (D197): the choices in the page's query string, so a friend or shop opens the same console
     and kit list. Unknown or out-of-range values fall back to the minimal setup; nothing else is read from the link. */
  const S1 = ['laptop', 't156', 't101'];
  function toQuery(c) {
    c = fix(c);
    return new URLSearchParams({ pc: c.pc, n: c.n, kb: c.kb, xu: c.xu, xt: c.xt, s1: c.s1, s2: c.s2, eth: c.eth ? 1 : 0, lap: c.lap ? 1 : 0 }).toString();
  }
  function fromQuery(q) {
    const p = new URLSearchParams(q), c = { ...PRESETS.minimal };
    if (!p.has('n')) return null;
    for (const k of ['n', 'kb', 'xu']) {
      const v = Number(p.get(k));
      if (p.has(k) && Number.isInteger(v) && v >= LIM[k][0] && v <= LIM[k][1]) c[k] = v;
    }
    if (XT[p.get('xt')]) c.xt = p.get('xt');
    if (COMPUTER[p.get('pc')]) c.pc = p.get('pc');
    if (S1.includes(p.get('s1'))) c.s1 = p.get('s1');
    if (SCR[p.get('s2')]) c.s2 = p.get('s2');
    for (const k of ['eth', 'lap']) if (p.has(k)) c[k] = p.get(k) === '1';
    return fix(c);
  }
  /* open price (sales plan, Zyad 21 Dec 2026): the price of the console as configured, every euro on screen.
     Amounts excl. VAT. Parts = the configured kit list at its lowest prices, without the screens (never in the box).
     Per-unit figures come from the plan: a fader module kit, and a wing starter (programmer + one fader module), so
     programmer = wing starter minus one module. Key modules and the computer module (pc) have no plan figure yet: ours are estimates.
     No packages (Zyad): the configuration is sold as one whole. Margin split as SPLIT shows. */
  const RATE = 30, VAT = 0.21, PRICED = '21 December 2026';
  /* two routes per configuration (Zyad): build it yourself from the Buy list (the design is free, nothing goes to us),
     or buy it built and tested, ready to play, at this price. Figures per unit from the plan's built products. */
  const BUILT = { hours: { mod: 3, prog: 4, key: 1.5, pc: 1.5 }, box: { base: 6, mod: 2 } };
  const DIY_HOURS = { mod: 3.5, prog: 6, key: 1.5, pc: 1.5 };   // the buyer's own time, from the plan (module 3-4 h, wing starter 8-10 h)
  const PRINTS = { mod: 10, prog: 25, key: 6, pc: 10 };   // PLA + printer wear per unit (plan: module 10, wing starter 35)
  const SPLIT = [
    { k: 'tax', name: 'Taxes', pct: 30, what: 'Income tax and Zvw on the profit (VAT is its own line)' },
    { k: 'zc', name: 'Zcenery', pct: 50, what: 'Servers, domain, email and the AI that builds Zcenery, test gear and EMC tests, warranty swaps and spare parts' },
    { k: 'zyad', name: 'Design work', pct: 20, what: 'Pay on top of the work line, for the design work behind the product' }];
  /* DIY kit (Zyad, 21 Dec): we ship every part of the configuration; printed parts are an option.
     Packing time per unit (programmer + each module), more with the prints. Margin: as MARGIN, like built. */
  const DIY = { hours: 0.5, printHours: 0.75, box: { base: 6, mod: 1 } };
  /* margin per order (Zyad, 21 Dec 13:17, replaces the flat EUR 60): EUR 60 plus 40 % of the parts (excl. VAT), the
     same for both routes, so a bigger console also pays for its warranty swaps and support. */
  const MARGIN = { base: 60, pct: 40 };
  const margin = parts => MARGIN.base + parts * MARGIN.pct / 100;
  /* shipping (sales plan): the real PostNL cost incl. VAT. NL online label 0-10 kg; BE is an estimate until the
     abroad tariff is checked. Pickup in Bussum is free. NL and BE only. */
  const SHIP = { NL: { small: 6.95, big: 6.95 }, BE: { small: 15, big: 18 }, pickup: { small: 0, big: 0 } };
  const MOLLIE = 0.32;   // iDEAL fee per payment
  const DEPOSIT = 0.5;   // Dutch law (BW 7:26): a consumer can be asked to prepay at most half
  const r2 = v => Math.round(v * 100) / 100;
  /* a per-unit figure (hours, prints) for the programmer and every module of the console */
  const perUnit = (f, c) => f.prog + c.n * f.mod + c.kb * f.key + (wingPc(c) ? f.pc : 0);
  function diyHours(c) { c = fix(c); return c.n ? perUnit(DIY_HOURS, c) : 0 }
  /* the price of the configured console: o.route 'built' (default, ready to play) or 'diy' (the parts kit, o.prints
     adds the printed parts); o.ship 'NL', 'BE' or 'pickup' adds shipping (none when left out) */
  function price(c, o = {}) {
    c = fix(c);
    if (!c.n) return null;   // no console: nothing to build or buy from us
    const units = 1 + joints(c), diy = o.route === 'diy', withPrints = !diy || !!o.prints;
    const parts = order(c).R.filter(r => r.g !== 'Screens').reduce((a, r) => a + r.lo, 0) / (1 + VAT);
    const prints = withPrints ? perUnit(PRINTS, c) : 0;
    const hours = diy ? units * (withPrints ? DIY.printHours : DIY.hours) : perUnit(BUILT.hours, c);
    const work = hours * RATE;
    const boxes = diy ? DIY.box : BUILT.box, box = boxes.base + joints(c) * boxes.mod + MOLLIE;
    const ship = SHIP[o.ship] ? SHIP[o.ship][diy ? 'small' : 'big'] / (1 + VAT) : 0;
    return total({ route: diy ? 'diy' : 'built', withPrints, parts, prints, hours, work, box, margin: margin(parts), ship });
  }
  function total(P) {
    const excl = P.parts + P.prints + P.work + P.box + P.margin + P.ship, vat = excl * VAT, t = r2(excl + vat);
    return { ...P, excl, vat, total: t, deposit: r2(t * DEPOSIT), split: SPLIT.map(x => ({ ...x, eur: P.margin * x.pct / 100 })) };
  }
  /* the parts store (Zyad, 21 Dec): single parts at what we pay (incl. VAT), only parts we have ordered and tried.
     One fixed fee per order: packing, a small box, the payment fee and the margin (sales plan). */
  const STORE = [
    { id: 'fader', name: 'Motorized fader ALPS RSA0N11M9A0J (100 mm, 10 V, touch)', eur: 13.5 },
    { id: 'tb6612', name: 'TB6612FNG motor driver board (2 faders)', eur: 4.75 },
    { id: 'mcp3008', name: 'MCP3008 8-ch 10-bit ADC (DIP)', eur: 4 },
    { id: 'mpr121', name: 'MPR121 touch sensor board', eur: 4 },
    { id: 'pico', name: 'Raspberry Pi Pico, RP2040', eur: 5.5 },
    { id: 'header', name: '40-pin male header', eur: 0.4 },
    { id: 'sit65', name: 'SIT65HVD08P RS485 chip, 8-pin DIP, 3.3 V', eur: 1.5 },
    { id: 'lm2596', name: 'LM2596 step-down board, 3 A', eur: 3 },
    { id: 'microusb', name: 'Micro-USB cable, 1 m', eur: 2.75 },
    { id: 'wire', name: 'Solid hook-up wire 0.33 mm², 1 m', eur: 1.25 },
    { id: 'dcjack', name: 'DC jack 5.5 mm to screw terminal', eur: 1 }];
  /* store margin (Zyad, 21 Dec): 40 % of the parts, without the EUR 60 base; packing and the box come on top */
  const STORE_FEE = { hours: 0.25, box: 2, pct: 40 }, STORE_MAX = 50;
  /* "fader:4,pico:2" ⇄ [{ id, q }]: unknown parts and bad amounts are left out */
  function parseLines(s) {
    const out = [];
    String(s || '').split(',').forEach(x => {
      const [id, q] = x.split(':'), n = Number(q);
      if (STORE.some(p => p.id === id) && Number.isInteger(n) && n >= 1 && n <= STORE_MAX && !out.some(l => l.id === id)) out.push({ id, q: n });
    });
    return out;
  }
  const lineString = L => L.map(l => l.id + ':' + l.q).join(',');
  function storePrice(lines, o = {}) {
    const items = parseLines(lineString(lines || [])).map(l => { const p = STORE.find(x => x.id === l.id); return { ...l, name: p.name, unit: p.eur, eur: p.eur * l.q } });
    if (!items.length) return null;
    const parts = items.reduce((a, x) => a + x.eur, 0) / (1 + VAT), hours = STORE_FEE.hours;
    const ship = SHIP[o.ship] ? SHIP[o.ship].small / (1 + VAT) : 0;
    return { items, ...total({ route: 'parts', withPrints: false, parts, prints: 0, hours, work: hours * RATE, box: STORE_FEE.box + MOLLIE, margin: parts * STORE_FEE.pct / 100, ship }) };
  }
  const ZC = { SIZE, LIM, SCR, PRESETS, XT, COMPUTER, ext, wingPc, width, fix, keys, leds, watts, toQuery, fromQuery, groups, shop, printed, order, summary, range, eur,
    BUILT, DIY, MARGIN, PRINTS, SPLIT, RATE, VAT, PRICED, SHIP, DEPOSIT, STORE, STORE_FEE, price, diyHours, storePrice, parseLines, lineString };
  if (typeof module !== 'undefined' && module.exports) module.exports = ZC; else root.ZC = ZC;
})(this);

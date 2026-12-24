# Data model / ERD (Step 1.2)

Everything below is saved in one show file (`.zhow`, versioned JSON; shows saved before D103 are `.zcene` and still open). The fixture library is shared between shows and lives on the Data partition; a show stores a **copy** of each fixture type it uses, so a show file always opens on another console.

```mermaid
erDiagram
  SHOW ||--o{ UNIVERSE : has
  SHOW ||--o{ FIXTURE : patches
  SHOW ||--o{ FIXTURE_TYPE : "embeds copy of"
  SHOW ||--o{ GROUP : has
  SHOW ||--o{ LOOK : "look list (D101)"
  LOOK ||--o{ CUE : "played by, linked"
  SHOW ||--o{ ZINGER : "line-up, .zhow (D103)"
  ZINGER ||--o{ ZONG : "songs, .zong"
  ZONG ||--o{ ZCENE : "scenes, .zcene"
  ZONG ||--o| MINI_ZONG : "plays after it (D104)"
  MINI_ZONG ||--o{ ZCENE : "each with fade + hold"
  ZINGER ||--o{ FIXTURE : "own fixtures, placed by the technician"
  SHOW ||--o{ CUE_LIST : has
  SHOW ||--o{ EFFECT : has
  SHOW ||--o{ PRESET : "your own effects (D77)"
  SHOW ||--o{ EXECUTOR : has
  SHOW ||--|| STAGE : has
  SHOW ||--o| PLAYBACK : "where everything was (D89)"
  SHOW ||--o| SETUP : "DMX outputs (D89)"
  PLAYBACK ||--o{ FADER_STATE : "per page, per fader"
  STAGE ||--o{ SCENERY_PIECE : contains
  FIXTURE }o--|| SCENERY_PIECE : "hangs on (truss)"

  UNIVERSE ||--o{ OUTPUT_BINDING : "sent via"
  FIXTURE_TYPE ||--|{ MODE : has
  MODE ||--|{ CHANNEL : has
  FIXTURE }o--|| FIXTURE_TYPE : "is a"
  FIXTURE }o--|| MODE : "uses"
  FIXTURE }o--|| UNIVERSE : "patched in"
  GROUP }o--o{ FIXTURE : contains
  CUE_LIST ||--|{ CUE : has
  CUE ||--o{ CUE_VALUE : stores
  CUE_VALUE }o--|| FIXTURE : for
  CUE ||--o{ EFFECT_INSTANCE : starts
  EFFECT_INSTANCE }o--|| EFFECT : uses
  EFFECT_INSTANCE }o--|| GROUP : "applied to"
  EXECUTOR }o--o| CUE_LIST : controls

  SHOW {
    string name
    int format_version "for migrations"
    datetime saved_at
    object room "D163: w, d, h in metres; a show without one gets a room around its rig"
  }
  UNIVERSE {
    int number "1..n"
    string label
  }
  OUTPUT_BINDING {
    enum driver "EnttecPro | PicoDmx | ArtNet | Sacn"
    string target "port, IP or sACN universe"
  }
  FIXTURE_TYPE {
    string id "e.g. ofl/clay-paky/sharpy"
    string manufacturer
    string model
  }
  MODE {
    string name "e.g. 16ch"
  }
  CHANNEL {
    int offset "0-based"
    enum attribute "Dimmer | Pan | Tilt | ColorR | ..."
    enum resolution "Coarse | Fine"
    int default_value
  }
  FIXTURE {
    int fixture_id "operator number"
    string name
    int address "1..512"
    float truss_offset_m "position along its truss"
    enum side "Under | Left | Right (leg of its truss, D78)"
    float y_m "height on the leg"
    float rot_pan
    float rot_tilt
  }
  GROUP {
    int number
    string name
  }
  CUE_LIST {
    int number
    string name
    enum mode "Sequence | Chase"
  }
  CUE {
    decimal number "e.g. 1, 1.5, 2"
    string label
    string note "for the operator, shown while it plays (D95)"
    int look "the look it plays, linked (D101); empty = its own values"
    float fade_in_s
    float fade_out_s
    float delay_s
    enum trigger "Go | Follow"
  }
  CUE_VALUE {
    enum attribute
    int value "16-bit, 0..65535"
  }
  EFFECT {
    int number
    enum shape "Sine | Square | Saw | Pulse | Bounce | Random"
    enum with "second attribute, a quarter cycle later (circles)"
    float rate_hz
    float size
    float phase_spread "degrees over the group"
  }
  PRESET {
    string name
    enum kind "Intensity | Colour | Movement | Beam"
  }
  EFFECT_INSTANCE {
    enum attribute
  }
  EXECUTOR {
    int page
    int slot "1..12, grows with modules"
    enum fader_function "Master | Crossfade | Rate"
    enum key_functions "Go | Flash | Pause ..."
  }
  PLAYBACK {
    int page "page on screen"
    float grand_master
    cue programmer "values not stored yet, and their parts"
    int_list selection
    bool haze
  }
  FADER_STATE {
    float level "0..1"
    int cue "cue it was on"
  }
  LOOK {
    int id
    string name
    map values "fixture id to attribute values"
    list parts "fixture sets and their effects (D83)"
  }
  ZINGER {
    string name "artist, saved as .zinger"
    time slot "start in the running order"
    list fixtures "own fixtures: type, name, group"
    list groups "own groups, merged into a venue group"
  }
  ZONG {
    string name
    int bpm
    int length "seconds"
    bool live "bars follow the tapped tempo"
  }
  ZCENE {
    string name
    enum trigger "Go | Time | Bar"
    map groups "group to values"
    map fixtures "fixture to values"
    list effects "per group"
    array specials "D160: kind, beats, grp or ids (none: every lamp), go; on the wing after the scenes"
  }
  SETUP {
    bool artnet
    string artnet_to
    bool sacn
    list usb "port, kind, universe"
  }
  STAGE {
    float width_m
    float depth_m
    float height_m
  }
  SCENERY_PIECE {
    enum type "Deck | Truss | LedWall | Stairs | Speaker | Performer"
    float x_m
    float z_m
    int rotation_deg "0, 90, 180, 270"
    float width_m
    float depth_m
    float height_m
    bool legs "truss only"
  }
```

## Design choices

- **Values are stored per attribute, not per DMX channel.** A cue says "Dimmer = 100 %", not "channel 37 = 255". That makes cues survive a re-patch or a fixture mode change.
- **Values are 16-bit** everywhere internally; 8-bit fixtures just use the top byte. One code path (DRY).
- **Cues store only changed values** (tracking): a cue holds what changes, and the engine tracks earlier values forward. This is how most professional consoles behave and keeps show files small.
- **Everything you set up is in the show file (D89).** Besides the stage, fixtures, groups, palettes, presets, cue lists and faders, a save keeps where everything *was*: every fader's level and the cue it was on, the page, the grand master, the programmer (values not stored yet), the selection and Haze. Opening the show puts the cues straight back and fades the faders in over 3 seconds; touching a fader takes it over. The DMX outputs (Art-Net, sACN, USB interfaces) are saved with the show too and taken over when it opens, so the show plays on the same outputs.
- **Only what belongs to the console itself** (screen layout, the last opened show) stays in `settings.json`.
- **Saving faders doesn't flood the versions.** A change to the show is saved after 2 seconds with a new version; faders that only moved are saved every 30 seconds (and on shut down) without one.

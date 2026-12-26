# The game's UI: menus

What has been recovered about the menus and VGUI. The plan and its progress are in `docs/ui.md`,
the RUI elements in `docs/ui-elements.md`.

## The pause and settings menus

What R5Reloaded's scripts and layouts build, read from the install
(`platform/scripts/resource/ui/menus/`, `platform/scripts/vscripts/ui/`), with each ConVar's
image value from `tools/convars.py` (default string, flags, range when it has one). A default
marked mod or `gamesdk.dll` is not in the image: R5Reloaded registers it ("The ConVar files"). Labels are localization tokens (`#…`); a row's label and description come from the
script's `SetupSettingsButton` or `SetupSettingsSlider`, its options and ConVar from the
layout. Rows are listed in the layout's order, which is the order on screen (each pinned
under the one before).

**Escape.** In a match, Escape reaches `UICodeCallback_ToggleInGameMenu` and opens
`SystemMenu` (`OpenSystemMenu`). `UpdateSystemPanel` fills the buttons in order: `#SETTINGS`
(opens `MiscMenu`), then the mode's extras (none in a plain match), then `#LEAVE_MATCH`
(`LeaveDialog`); `#RETURN_TO_LOBBY` instead in the firing range or training. The text at the
bottom is empty unless the playlist is one of R5Reloaded's named modes or `is_practice_map`.

**Tabs** (`InitSettingsPanel`), in order, with the details panel's default image:
`#HUD` (`settings_hud`), `#MOUSE_KEYBOARD` (PC only, `settings_pc`), `#CONTROLLER`
(`settings_gamepad`), `#VIDEO` (`settings_video`), `#AUDIO` (`settings_audio`); images under
`rui/menu/settings/`. Footer: `#B_BUTTON_CLOSE` / `#CLOSE`.

Gameplay (`#HUD`). Rows from `SwchAccessibility` on, and the accessibility header, show only
when `IsAccessibilityAvailable()` (native, not yet read); `SwitchChatMessages` is PC only.

| Row | Label | ConVar | Options (label value) | Default | Flags |
|---|---|---|---|---|---|
| `SwitchLootPromptStyle` | `#HUD_SETTING_LOOTPROMPTYSTYLE` | `hud_setting_showMedals` | `COMPACT` 0, `DEFAULT` 1 | 1 | `0x1000000` |
| `SwitchShotButtonHints` | `#HUD_SHOW_BUTTON_HINTS` | `hud_setting_showButtonHints` | `OFF` 0, `ON` 1 | 1 | `0x1000000` |
| `SwitchDamageIndicatorStyle` | `#HUD_SETTING_HITINDICATORSTYLE` | `hud_setting_damageIndicatorStyle` | `OFF` 0, `CROSSHAIR` 1, `CROSSHAIR_SHEILDS` 2 | 2 | `0x1000000` |
| `SwitchDamageTextStyle` | `#HUD_SETTING_DAMAGETEXTSTYLE` | `hud_setting_damageTextStyle` | `OFF` 0, `STACKING` 1, `FLOATING` 2, `BOTH` 3 | 1 | `0x1000000` |
| `SwitchPingOpacity` | `#HUD_SETTING_PINGOPACITY` | `hud_setting_pingAlpha` | `DEFAULT` 1.0, `FADED` 0.5 | 1.0 | `0x1000000` |
| `SwitchShowObituary` | `#HUD_SHOW_OBITUARY` | `hud_setting_showObituary` | `OFF` 0, `ON` 1 | 1 | `0x1000000` |
| `SwitchRotateMinimap` | `#HUD_ROTATE_MINIMAP` | `hud_setting_minimapRotate` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwitchWeaponAutoCycle` | `#SETTING_WEAPON_AUTOCYCLE` | `weapon_setting_autocycle_on_empty` | `OFF` 0, `ON` 1 | 1 | `0x41000200` |
| `SwitchAutoSprint` | `#SETTING_AUTOSPRINT` | `player_setting_autosprint` | `OFF` 0, `ON` 1 | 0 | `0x41000000` |
| `SwitchPilotDamageIndicators` | `#HUD_PILOT_DAMAGE_INDICATOR_STYLE` | `damage_indicator_style_pilot` | `INDICATOR_2D_ONLY` 0, `INDICATOR_3D_ONLY` 2, `INDICATOR_BOTH` 1 | 2 | `0x1000000` |
| `SwitchDamageClosesMenu` | `#HUD_DAMAGE_CLOSES_MENU` | `player_setting_damage_closes_deathbox_menu` | `OFF` 0, `ON` 1 | 1 | `0x1000000` |
| `SwitchShowHealthbars` | `#HUD_SHOW_HEALTHBARS` | `enable_healthbar` | `OFF` 0, `ON` 1 | 1 (mod, 0 to 1) | `0x80080` |
| `SwitchStreamerMode` | `#HUD_STREAMER_MODE` | `hud_setting_streamerMode` | `OFF` 0, `KILLER` 1, `ALL` 2 | 0 | `0x1000000` |
| `SwitchAnalytics` | `#HUD_PIN_OPT_IN` | `pin_opt_in` | `DISABLED` 0, `ENABLED` 1 | 1 | `0x1000000` |
| subheader | `#MENU_ACCESSIBILITY` | | | | |
| `SwchColorBlindMode` | `#COLORBLIND_MODE` | `colorblind_mode` | `OFF` 0, `PROTANOPIA` 1, `DEUTERANOPIA` 2, `TRITANOPIA` 3 | 0 (0 to 3) | `0x41000000` |
| `SwchSubtitles` | `#SUBTITLES` | `closecaption` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwchSubtitlesSize` | `#SUBTITLE_SIZE` | `cc_text_size` | `SUBTITLES_NORMAL` 0, `_LARGE` 1, `_HUGE` 2 | 0 | `0x1000000` |
| `SwchAccessibility` | `#MENU_CHAT_ACCESSIBILITY` | `hud_setting_accessibleChat` | `OFF` 0, `VISUAL` 1, `AUDIO` 2, `VISUAL_AUDIO` 3 | 0 | `0x1000000` |
| `SwchChatSpeechToText` | `#MENU_CHAT_SPEECH_TO_TEXT` | `speechtotext_enabled` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwitchChatMessages` | `#MENU_CHAT_TEXT_TO_SPEECH` | `hudchat_play_text_to_speech` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwitchEnableMotd` | `#HUD_ENABLE_MOTD` | `enable_motd` | `OFF` 0, `ON` 1 | 1 (mod, 0 to 1) | `0x80080` |
| `SwitchShowMotd` | `#HUD_SHOW_MOTD` | `open_motd_once_per_server` | `OFF` 0, `ON` 1 | 1 (mod, 0 to 1) | `0x80080` |
| `SwitchShowPos` | `#HUD_SHOW_POS` | `cl_showpos_archived` | `OFF` 0, `ON` 1 | 0 (mod, 0 to 1) | `0x80080` |
| `SwitchShowFPS` | `#HUD_SHOW_FPS` | `cl_showfps_archived` | `OFF` 0, `ON` 1 | 0 (mod, 0 to 1) | `0x80080` |
| `SwitchShowDevWarning` | `#HUD_SHOW_DEV_WARNING` | `show_dev_warning_dialogue` | `OFF` 0, `ON` 1 | 1 (mod, 0 to 1) | `0x80080` |
| `SwitchMovementOverlay` | `#HUD_SHOW_MOVE_OVERLAY` | `enable_movement_overlay` (also a command) | `OFF` 0, `ON` 1 | 0 (mod, 0 to 1) | `0x80080` |

Option labels are `#SETTING_<name>` unless written with their own `#`. The list's order is
the order the arrows step through (`INDICATOR_3D_ONLY` 2 before `INDICATOR_BOTH` 1).

Mouse/Keyboard. Sliders have a text entry beside them (`SliderControlTextEntrySmall`).

| Row | Label | ConVar | Options | Default | Flags |
|---|---|---|---|---|---|
| `SldMouseSensitivity` | `#MOUSE_SENSITIVITY` | `mouse_sensitivity` | slider 0.2 to 20, step 0.2 | 5 (0.1 to 20) | `0x80` |
| `SldMouseSensitivityZoomed` | hidden (`visible 0`) | `mouse_zoomed_sensitivity_scalar_0` | slider 0.2 to 10, step 0.2 | 1.0 (0.1 to 20) | `0x80` |
| `BtnLookSensitivityMenu` | `#MENU_MOUSE_SENSITIVITY_ZOOM` | opens `ControlsAdvancedLookMenuPC` | | | |
| `SwchMouseAcceleration` | `#MOUSE_ACCELERATION` | `m_acceleration` | `OFF` 0, `ON` 1 | 0 | `0x80` |
| `SwchMouseInvertY` | `#MOUSE_INVERT` | `m_invert_pitch` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwchLightingEffects` | `#LIGHTING_EFFECTS` | `chroma_enable` | `OFF` 0, `ON` 1 | 1 | `0x80` |
| `listpanel_keybindlist` | the key bind list (engine) | binds | | | |

The ADS menu (`ads_controls_pc.res`, title `#CONTROLS_ADVANCED_LOOK`): `SldMouseSensitivity`
again, `SldMouseSensitivityZoomed` (`#MOUSE_SENSITIVITY_ZOOM`,
`mouse_zoomed_sensitivity_scalar_0`), subheader `#MENU_PEROPTICADS`, `SwchCustomADSEnabled`
(`#PEROPTICADS_ENABLED`, `mouse_use_per_scope_sensitivity_scalars`, default 0, `0x80`), and
`SldSensitivity0` to `SldSensitivity7` (`#PEROPTICADS_0` to `_6` labelled in the script,
`mouse_zoomed_sensitivity_scalar_0` to `_7`, sliders 0.2 to 10 step 0.2, each default 1.0, 0.1
to 20, `0x80`). The per-optic sliders show only with the switch on.

Controller.

| Row | Label | ConVar | Options | Default | Flags |
|---|---|---|---|---|---|
| `BtnGamepadLayout` | `#GAMEPAD_SET_BINDS` | opens `GamepadLayoutMenu` | | | |
| `SwchStickLayout` | `#STICK_LAYOUT` | `gamepad_stick_layout` | `SETTING_DEFAULT` 0, `SOUTHPAW` 1, `LEGACY` 2, `LEGACY_SOUTHPAW` 3 | 0 | `0x1000000` |
| `SwchTapToUse` | `#TAPTOUSE` | `gamepad_use_type` | `HOLDTOUSE_TAPTORELOAD` 0, `TAPTOUSE_HOLDTORELOAD` 1, `TAPTOUSE_TAPTORELOAD` 2 | 2 | `0x1000000` |
| `SwchHoldToCrouch` | `#HOLDTOCROUCH` | `gamepad_togglecrouch_hold` | `HOLDTOCROUCH_OFF` 0, `_ON` 1 | 0 | `0x1000000` |
| `SwchToggleGamepadADS` | `#GAMEPAD_TOGGLE_ADS` | `gamepad_toggle_ads` | `GAMEPAD_TOGGLE_ADS_OFF` 0, `_ON` 1 | 0 | `0x1000000` |
| `SwchTriggerDeadzone` | `#GAMEPAD_TRIGGER_DEADZONES` | `gamepad_trigger_threshold` | `TRIGGERDEADZONE_NONE` 0, `_DEFAULT` 30, `_MODERATE` 64, `_HIGH` 128, `_MAX` 255 | 30 | `0x1000000` |
| `SldCursorVelocity` | `#GAMEPAD_CURSOR_VELOCITY` | `gameCursor_velocity` (the image's `gameCursor_Velocity`) | slider 1300 to 4300, step 100 | 1300.0 | `0x1000000` |
| subheader | `#MENU_LOOKMOVE` | | | | |
| `SwchLookSensitivity` | `#LOOK_SENSITIVITY` | `gamepad_aim_speed` | `SENSITIVITY_VERYLOW` 0 … `_INSANE` 7 (eight) | 2 (0 to 7) | `0x1000000` |
| `BtnLookSensitivityMenu` | `#MENU_SENSITIVITY` | opens the ADS look menu | | | |
| `SwchLookSensitivityADS` | hidden (`visible 0`) | `gamepad_aim_speed_ads_0` | `SENSITIVITY_SAME` −1, then as above | −1 (−1 to 7) | `0x1000000` |
| `SwchLookAiming` | `#LOOKSTICK_AIMING` | `gamepad_look_curve` | `LOOKSTICK_AIMING_0` 0 … `_4` 4 | 0 (0 to 4) | `0x1000000` |
| `SwchLookDeadzone` | `#LOOK_DRIFT_GUARD` | `gamepad_deadzone_index_look` | `NONE` 0, `SMALL` 1, `LARGE` 2 | 1 | `0x1000000` |
| `SwchMoveDeadzone` | `#MOVE_DRIFT_GUARD` | `gamepad_deadzone_index_move` | `SMALL` 1, `LARGE` 2 | 1 | `0x1000000` |
| `SwchLookInvert` | `#LOOK_INVERT` | `joy_inverty` | `OFF` 0, `INVERTED` 1 | 0 | `0x1000000` |
| `SwchVibration` | `#VIBRATION` | `joy_rumble` | `OFF` 0, `ON` 1 | 1 | `0x1000000` |
| `BtnControllerOpenAdvancedMenu` | `#OPEN_ADVANCED_LOOK_CONTROLS` | opens `ControlsAdvancedLookMenu` | | | |

With `gamepad_custom_enabled` on, the look rows are disabled and their
`#CONTROLS_ADVANCED_LOOK_ENABLED` labels show (`panel_controls_gamepad.nut`). The advanced
look menu (`advanced_look_controls.res`): `gamepad_custom_enabled` 0, `_deadzone_in` 0.15
(slider 0 to 0.5), `_deadzone_out` 0.02 (0.01 to 0.3), `_curve` 10.0 (0 to 30),
`_assist_on` 1, `_hip_yaw` 160.0, `_hip_pitch` 120.0 (0 to 500), `_hip_turn_yaw` 220.0,
`_hip_turn_pitch` 0.0 (0 to 250), `_hip_turn_time` 0.33, `_hip_turn_delay` 0.0 (0 to 1), and
the same six for `_ads_`: 110.0, 75.0, 30.0, 30.0, 1.0, 0.25; all `gamepad_custom_*`, flags
`0x1000000`.

Video. The engine panel sets its own rows (no ConVar in the layout) except four:

| Row | Label | ConVar | Options | Default | Flags |
|---|---|---|---|---|---|
| `SwchDisplayMode` | `#DISPLAY_MODE` | engine | `#GameUI_Fullscreen`, `#GameUI_Windowed`, `#GameUI_BorderlessWindow` | | |
| `SwchAspectRatio` | `#ASPECT_RATIO` | engine | | | |
| `SwchResolution` | `#RESOLUTION` | engine | `%i x %i%s` | | |
| `SldBrightness` | `#BRIGHTNESS` | engine | slider 0 to 1, step 0.05 | | |
| `SldFOV` | `#FOV` | engine; `cl_fovScale` has the slider's range (unconfirmed) | slider 1.0 to 1.7, step 0.0275 | 1.27216005 (1 to 1.7) | `0x41000200` |
| `SwchColorBlindMode` | hidden (`visible 0`; on the Gameplay tab) | | | | |
| `SwchSprintCameraSmoothing` | `#SPRINT_VIEW_SHAKE` | engine | | | |
| subheader | `#MENU_ADVANCED` | | | | |
| `SwchVSync` | `#VSYNC` | engine | `#DOUBLE_BUFFERED`, `#TRIPLE_BUFFERED`, `#ADAPTIVE_VSYNC`, `#ADAPTIVE_VSYNC_HALF`, `#DYNAMIC_VSYNC`, off | | |
| `SwchReflex` | `#REFLEX` | `settings_reflex` | Off 0, On 1, On + Boost 2 | 1 (`gamesdk.dll`) | `0x80000` |
| `SwchAntiLag` | `#ANTILAG` | `settings_antilag` | Off 0, On 1 | 1 (`gamesdk.dll`) | `0x80000` |
| `SldFpsMax` | `#FS_FPS_MAX` | `fps_max` | slider −1 to 300, step 1 | −1 | `0x80080` |
| `SldAdaptiveRes` | `#ADAPTIVE_RES` | engine | slider from 0, step 1 | | |
| `SwchAdaptiveSupersample` | `#ADAPTIVE_SUPERSAMPLE` | engine | | | |
| `SwchAntialiasing` | `#ANTIALIASING` | engine | | | |
| `SwchTextureDetail` | `#TEXTURE_QUALITY` | engine | | | |
| `SwchLODQuality` | `#LOD_QUALITY` | `r_lod_switch_scale` | `LOD_0` 0 … `LOD_9` 9 | 1 | `0x40000000` |
| `SwchFilteringMode` | `#MENU_TEXTURE_FILTERING` | engine | `#GameUI_Bilinear`, `#GameUI_Trilinear`, `#GameUI_Anisotropic2X` to `16X` | | |
| `SwchAmbientOcclusionQuality` | `#MENU_AMBIENT_OCCLUSION_QUALITY` | engine | | | |
| `SwchSunShadowCoverage` | `#MENU_SUN_SHADOW_COVERAGE` | engine | | | |
| `SwchSunShadowDetail` | `#MENU_SUN_SHADOW_DETAILS` | engine | | | |
| `SwchSpotShadowDetail` | `#MENU_SPOT_SHADOW_DETAILS` | engine | | | |
| `SwchVolumetricLighting` | `#VOLUMETRIC_LIGHTING` | engine | | | |
| `SwchDynamicSpotShadows` | `#MENU_DYNAMIC_SPOT_SHADOWS` | engine | | | |
| `SwchModelDetail` | `#MENU_MODEL_DETAIL` | engine | | | |
| `SwchEffectsDetail` | `#MENU_EFFECT_DETAIL` | engine | | | |
| `SwchImpactMarks` | `#MENU_IMPACT_MARKS` | engine | | | |
| `SwchRagdolls` | `#MENU_RAGDOLLS` | engine | | | |

The engine's option labels near the row names include `#gameui_low`, `#gameui_medium`,
`#gameui_high`, `#SETTING_MINIMAL`, `#SETTING_NORMAL`, `#ASPECT_21_9`, `#ASPECT_TALL`,
`#ASPECT_LEGACY`. Which row takes which, and each row's ConVar, are not read yet.
`LblTextureStreamWarning` and `LblFPSWarning` are hidden labels the panel shows.

Audio.

| Row | Label | ConVar | Options | Default | Flags |
|---|---|---|---|---|---|
| `SldMasterVolume` | `#MASTER_VOLUME` | `sound_volume` | slider 0 to 1, step 0.05 | 1 | `0x1000000` |
| `SwchAudioLanguage` | `#AUDIO_LANGUAGE` | `miles_language` | `#GAMEUI_LANGUAGE_ENGLISH` english, `_FRENCH`, `_GERMAN`, `_ITALIAN`, `_JAPANESE`, `_KOREAN`, `Chinese` mandarin, `_POLISH`, `_RUSSIAN`, `_SPANISH` | empty | `0x1000000` |
| subheader | `#MENU_VOICE_CHAT` | | | | |
| `SwchPushToTalk` | `#OPTIONS_MENU_VOICE_CHAT_MIC` | `TalkIsStream` | `PTT` 0, `OPENMIC` 1 | 0 | `0x80` |
| `SldOpenMicSensitivity` | `#OPEN_MIC_SENS` | `speex_quiet_threshold` | slider 0 to 10000, step 50 | 1300 | `0x80` |
| `SldVoiceChatVolume` | `#VOICE_CHAT_VOLUME` | `sound_volume_voice` | slider 0 to 1, step 0.05 | 1 | `0x80` |
| subheader | `#MENU_ADVANCED` | | | | |
| `SldSFXVolume` | `#MENU_SFX_VOLUME_CLASSIC` | `sound_volume_sfx` | slider 0 to 1, step 0.05 | 1 | `0x1000000` |
| `SldDialogueVolume` | `#MENU_DIALOGUE_VOLUME_CLASSIC` | `sound_volume_dialogue` | slider 0 to 1, step 0.05 | 1 | `0x1000000` |
| `SldMusicVolume` | `#MENU_MUSIC_VOLUME_CLASSIC` | `sound_volume_music_game` | slider 0 to 1, step 0.05 | 1 | `0x1000000` |
| `SldLobbyMusicVolume` | `#MENU_LOBBY_MUSIC_VOLUME` | `sound_volume_music_lobby` | slider 0 to 1, step 0.05 | 1 | `0x1000000` |
| `SwchSoundWithoutFocus` | `#SOUND_WITHOUT_FOCUS` | `sound_without_focus` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwchChatTextToSpeech` | `#MENU_CHAT_TEXT_TO_SPEECH` | `hudchat_play_text_to_speech` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwchChatSpeechToText` | `#MENU_CHAT_SPEECH_TO_TEXT` | `speechtotext_enabled` | `OFF` 0, `ON` 1 | 0 | `0x1000000` |
| `SwchSpeakerConfig` | `#WINDOWS_AUDIO_CONFIGURATION` | `miles_channels` | `ONE_CHANNEL` 1, `TWO_` 2, `FOUR_` 4, `SIX_` 6, `SEVEN_` 7, `EIGHT_` 8, `NINE_CHANNEL` 9 | 0 | `0x40000000` |

The two chat rows show only when `IsAccessibilityAvailable()`; `SwchAudioLanguage` is
enabled only when `IsAudioLanguageChangeAllowed()` (native, not yet read).

## The frame cap

`0x2970e0`, each frame, with the video config (material system `+0x180`):

- When `sv_cheats` is 0 and a flag (`0xb37b885`) is clear, an `fps_max` above 0 and below 30
  is set to 30 (`0x297192`).
- Windowed (`+0x14` bit 0, taken to be that) or with vsync off (`+0x17` 0): the cap is
  `fps_max` ("Frame rate limiter. -1 indicates the use of desktop refresh. 0 is unlocked.").
  - −1 becomes the desktop's refresh as a whole number (`0x1741e94`, 240 in the dump);
    59 and 60 become 59.94.
  - Then, for −1 only: with vsync off, at least 144; with vsync mode 3 or more, times 1.05.
- Otherwise the cap is `fps_max_vsync` (default 0), or the refresh when
  `fps_max_use_refresh` is set.
- A cap of 0 or less (NaN too) is 300: "0 is unlocked" does not hold in this build.
- At most 10000. What is done with the cap from `0x297274` on (the wait) is not read.

## The ConVar files

Where (`0xc93ed0`, `0xc93dd0`, `0xc93ca0`): the Saved Games known folder
(`4c5c32ff-bb9d-43b0-b5b4-2d72e54eaaa4`; failing that, CSIDL 5, Documents) plus
`/Respawn/Apex` (`/Respawn/Apex_fnf` with `-fnf` on the command line). Then by kind: 0
`/local/settings.cfg`, 1 `/profile/profile.cfg`, 2 `/local/videoconfig.txt`, 3 `/profile/savegames/`,
4 `previousgamestate.txt`, else `error.cfg`.

Reading (command `execPlayerConfig`, "Load player settings.", `0x22ffc0`): `settings.cfg`, then
`profile.cfg` (`0x22fea0`). A file of `0x3fff` bytes or more is not read. A file is run as
console commands (`0x20de80`): lines end at any byte below `0x20` but tab. A ConVar's line
sets it from a string.

Writing (`0x22fcb0`, both files, `settings.cfg` first):

- `settings.cfg`: the key binds (`0x241030`), then every ConVar with FCVAR_ARCHIVE (`0x80`).
- `profile.cfg`: every ConVar with FCVAR_ARCHIVE_PLAYERPROFILE (`0x1000000`).
- Each ConVar is a line `%s "%s"\n` (`0x212260`): name, then value. The value is its string, or
  `FCVAR_NEVER_AS_STRING` with that flag (`0x1000`). Commands are skipped.
- Order is by name, compared byte by byte with A to Z lowered (`0x466d30`).
- Binds: for each key, `bind_US_standard "KEY" "COMMAND" N` and `bind_held_US_standard` for its
  held binding (`%s "%s" "%s" %i\n`), with `\` and `"` escaped and CR and LF as `\r`, `\n`. N
  is a byte of the key's record (`+0x25`); the user's file has 1 on `MOUSE4`, `MWHEELUP`,
  `MWHEELDOWN` and `i`. Split-screen players' binds are `cmd%d %s "%s" "%s" %i`.
- The game's files on disk end lines with CR LF.

When: command `savePlayerConfig` ("Store player settings.", `0x230170`) sets a flag. The frame
code then writes both files once (`0x231d8e`, `0x2396c0`), when two more flags are set:
`0xb37c52f` (the binds were read, `0x23013b`) and `0xb37d969`. Scripts reach it through
`SetConVar*` (`0x8d48b0` and its neighbours). Each finds the ConVar, sets it from the value, and
queues `savePlayerConfig` only when the ConVar has `0x1000000`. So a script setting a
`settings.cfg` ConVar alone does not save. The settings menu's own script
(`lobby_panel_settings.nut`, `OnSettingsPanel_Hide`) only notes what changed and sends it to
telemetry. Other callers queue it too: the binds' natives (`SetAbilityBinding`, `0x7ab710`),
`0x5bc830`, `0x7894a0`.

Setting a ConVar:

- From a string (`0x470040`): first as a colour (`0x46ff90`, `sscanf` `%i %i %i %i`). Three or
  four numbers, each below 256 unsigned, alpha 255 when left out, become the int's bytes
  (r, g, b, a from the low byte); the float is that int.
  Otherwise `atof` (the CRT's, `0x11b2f0c`) as a float, an infinity or NaN taken as `FLT_MAX`,
  then clamped (`0x470300`).
  The clamp: below the minimum (`v <= min && min != v`) it is the minimum; otherwise above the
  maximum it is the maximum. When clamped, the string becomes the clamped value printed with
  `%f`. The int is the float truncated (`cvttss2si`).
  The string is kept as given, unless `0x1000`.
- From a float (`0x470340`): nothing when it equals the float. Otherwise it is clamped and the
  string printed with `%f`.
- From an int (`0x470420`): nothing when it equals the int. Otherwise the float is the int
  clamped, the int is truncated from it when clamped, and the string printed with `%d`.
- `ConVar::Create` (`0x470540`): the default is the string, read as above but not clamped.

The object: `+0x38` flags, `+0x48` parent (the one holding the value), `+0x50` default,
`+0x58` string, `+0x60` its size, `+0x68` float, `+0x6c` int, `+0x70`/`+0x74` has-min/min,
`+0x78`/`+0x7c` has-max/max. Its vtable's `+0x70`, `+0x78`, `+0x80` and `+0x98` are the three
setters and the clamp.

R5Reloaded's ConVars:

- `gamesdk.dll` registers `settings_reflex` and `settings_antilag`, default "1", flags
  `0x80000` (FCVAR_RELEASE), no range.
- Mods declare others in their `mod.vdf` ("ConVars": flags by name, "Values" default, min,
  max). The SDK's flag names map to the engine's bits: `ARCHIVE` `0x80`, `RELEASE`
  `0x80000`, `ARCHIVE_PLAYERPROFILE` `0x1000000`, and the rest of Source's (`gamesdk.dll`,
  `0x5a224` on).
- The enabled mods (`mods/mods.vdf`: Flowstate, kralstuff, movementgym, SDK.Core) declare
  seven of the menu's, all `ARCHIVE|RELEASE`, 0 to 1:
  - SDK.Core: `enable_motd` 1, `open_motd_once_per_server` 1, `cl_showpos_archived` 0,
    `cl_showfps_archived` 0, `show_dev_warning_dialogue` 1;
  - Flowstate: `enable_healthbar` 1, `enable_movement_overlay` 0.

Not settled: the game's files and the dump's flags disagree for twelve of the menu's ConVars.
The user's files of 2026-10-14 lack the seven mods' ConVars, and lack `fps_max` (`0x80080`),
`speex_quiet_threshold` and `TalkIsStream` (`0x80`) in `settings.cfg`. They also lack
`sound_volume` and `miles_language` (`0x1000000`) in `profile.cfg`. Yet they hold
`miles_channels`, whose flags are `0x40000000`. `IsFlagSet` (`0x46fe90`) is a plain test of the
parent's flags. So the flags must differ in the running game when it writes; check them with
the console's `find` once the game runs. lurch follows the dump.

## KeyValues and the layout files

The engine's KeyValues reader (`0x475dc0`) loads VGUI's `.res`, `.menu` and scheme files.

Tokens (`0x473350`): whitespace is bytes 9 to 13 and space; `//` at a token's start runs to the
end of the line (`0x47dd40`). A `"` starts a quoted token up to the next `"`, without escapes
for these files. `{` and `}` are tokens of their own. Any other token runs to whitespace, `"`,
`{`, `}` or NUL. Inside `[`...`]` whitespace does not end it, and a `]` after a `[` marks the
token a condition. So `#SETTINGS` unquoted is a value, and `564//-1568` is one token (the
scheme's `SettingsDetailsPanel` has such values). A token keeps at most 1023 bytes.

A file (`0x475dc0`): top-level keys in turn. `#include` and `#base` take the next token as a
file: an included file's keys are appended after the file's, a base is merged into them
(`0x475c60`, not read). Any other token names a
key; a condition may follow the name, then `{` and the block.

A block (`0x4765e0`): until `}`, a name, then an optional condition, then `{` and a nested
block, or a value. After a value one more token is read: a condition is evaluated, anything
else is put back. A false condition removes the key. A second condition after the first,
or an unquoted `}` as a value, ends the block with an error; the key stays, since a key is
added to its block (`0x474790`, at the end, so names repeat in file order) before its value is
read. Names are symbols compared without case (`0x59d3b0`), and a lookup takes the first.
A value is typed: `0x` and 16 hex digits is a 64-bit integer; else a float when `strtod` reads
further than `strtol` and to the end; else an integer when `strtol` (base 10) reads to the end
and is not out of range; else a string, as is an empty value.

Conditions (`0x475d60`, `0x4723d0`): a leading `[` and trailing `]` are dropped. The grammar:

- `0x4721b0`: terms joined by `&&` or `||`, of one precedence, left to right (so
  `$A || $B && $C` is `($A || $B) && $C`). After `|` or `&` the next byte must hold that
  byte's bits (`next & op == op`), with no space between.
- `0x4720d0`: a `!` node's value is its right side's negated; what stood before it is dropped.
- `0x471e70`: `(` an expression, then the next byte is taken as the `)` unchecked; `$` and
  letters, digits and `_` (under 127 bytes) is a symbol; digits are a number, true when not 0;
  a `!` leaves an empty node (false). Anything else does not parse.
- Evaluation (`0x472330`) takes both sides. A condition that does not parse is false.

Symbols, without `$` and case (`0x471d40`): `WIN32`, `WIN64`, `WINDOWS`, `PC` are true;
`GAMECONSOLE`, `DURANGO`, `PS4`, `DEMO` false. Then the table the video mode fills
(`0x406fa0`, through the KeyValues system's vtable `0x13aa1f0` `+0x40`): `WIN32WIDE` and
`WIN32HIDEF` 1; `WIN32LODEF`, `GAMECONSOLEWIDE`, `GAMECONSOLEHIDEF`, `GAMECONSOLELODEF`,
`ANAMORPHIC`, `DURANGO` 0; `WIDESCREEN_16_9` when width over height is above 1.77. Then
(`0x59d920`, `+0x48`): `GAMECONSOLESPLITSCREEN` and `GAMECONSOLEGUEST` false; a language
name (`ENGLISH`, `JAPANESE`, `GERMAN`, `FRENCH`, `SPANISH`, `ITALIAN`, `KOREAN`, `TCHINESE`,
`PORTUGUESE`, `SCHINESE`, `POLISH`, `RUSSIAN`, `TURKISH`) true when it is the game's
language (`english` by default); `CVAR_` names read a value not identified. Any other symbol
(`NX`, `NX_UI_PC`) is false.

The scheme (`0x524510`): the file's first key holds `BaseSettings`, `Colors`,
`InheritableProperties` and `ButtonChildGroups`. Each template in `InheritableProperties` is
resolved in order (`0x524790`): its `InheritProperties` key is removed, the named template is
resolved first, then its keys the template lacks are appended. A chain stops at 16, and where
it would repeat.

A panel:

- A file applies as LoadControlSettings does: each block of its first key goes to the panel of
  that name, or makes one (BuildGroup's ApplySettings, `0x48f500`, vtable `0x136e140` `+0x30`).
  Names match without case. A block named `menu` goes to a panel whose name starts with
  `menu`.
- A new panel (`0x48f760`) has the class of its block's own `ControlName`, read before any
  template, and the block's name.
- Its settings (`0x4ca3c0`): a copy of the block, then each key of the scheme template named by
  `InheritProperties` that the block lacks, appended; only top-level keys are compared, so a
  block's own `ruiArgs` hides the template's whole. The panel's ApplySettings (vtable `+0x2f8`)
  gets the copy.
- EditablePanel's ApplySettings (`0x49f980`), Frame's (`0x4a6cc0`) and CNestedPanel's
  (`0x979760`) apply Panel's (`0x4ca510`), then hand the settings to their build group: the
  settings' blocks become children. By RTTI, Frame, CNestedPanel, GridButtonListPanel and
  SliderControl derive from EditablePanel; Label, ImagePanel, RuiPanel, TextEntry, RichText
  and SectionedListPanel do not.
- CNestedPanel then loads its `controlSettingsFile`, when set, into its children. It warns
  when an ancestor has its name, but loads anyway.
- Button's ApplySettings (`0x499450`; RuiButton's `0x938ee0` calls BaseModHybridButton's
  `0x946bf0`, which calls it) reads `command`, `default`, `selected`, the sounds and click
  events, then the child groups in this order: `childGroupAlways`, `childGroupNormal`,
  `childGroupDisabled`, `childGroupFocused`, `childGroupSelected`, `childGroupLocked`,
  `childGroupNew` (`0x4998c0`). Each names a group of the scheme's `ButtonChildGroups`, whose
  blocks a new build group over the button makes into children. Each child is shown when the
  button's state holds that group's bit, and its vtable `+0x470` is called with whether the
  group is Always (what that does is not read).

## Layout and Solve

Panel's ApplySettings (`0x4ca510`) sets, in this order: `proportionalToParent`, position,
`navUp`, `navDown`, `navLeft`, `navRight`, `zpos`, size, `polyShape`,
`cursorPriority`, the title-safe insets, then `AutoResize` (`0x4c9d50`), `IgnoreScheme`,
`visible`, `enabled`, `mouseEnabled`, `tabPosition`, `tooltiptext`, `paintbackground`,
`paintborder`, `border`, `clip`, `activeInputExclusivePaint`, `xcounterscroll`/`ycounterscroll`,
`cursorVelocityModifier` (default 1.0), `fieldName`, `RoundedCorners`, the pin,
`pin_corner_to_cursor` (default 10), the colour overrides, `scriptID`, `classname`.

The reference for `r`, `c`, `f` and `%` is the screen (ISurface `+0x1a8`), or the parent's size
when `proportionalToParent` is 1.

- `xpos`, `ypos` (missing: the panel's current position): `r` or `R` is the reference less the
  value, `c` or `C` the value plus half the reference (integer halving), `%` is
  `(int)((float)atof(rest) / 100 * reference)`. Otherwise `atoi`. The value after `r`, `c` or
  none is scaled when the panel is proportional. Text after the number is ignored, so
  `564//-1568` is 564. Set before the size is read, so a size never moves a position.
- `wide`, `tall` (missing: the current size): `f` or `F` is the reference less the scaled
  value, `%` as above, otherwise the scaled `atoi`.
- `zpos`: an int, missing keeps the current one. `visible`: missing or 1 shows, 0 hides, any
  other value leaves it. `clip` (flag `+0x98` bit 16, read back by Panel `+0xb8`): missing or
  above 0 clips, 0 does not, below 0 leaves it.
- Positions and sizes are kept as 16-bit values in the VPanel (`+0x4c`, `+0x50`).

Scaling (scheme manager `0x1398350` `+0x78`, `0x523830`, then `+0x58`, `0x523600`, and `+0x68`,
`0x5236d0`): `(int)floorf((float)tall / 1080 * value)` in f32, the base being 1920 × 1080
(surface `+0xb8`, `0x530d60`). With `vgui_EnableFixedAspectScaling` 1 (the image's default)
`tall` is that of the largest 16:9 inside the screen (`0x5458f0`): when `1080 / h <= 1920 / w`
it is `(int)(1080 / (1920 / w))`, else `h`. So at 1920 × 1080 nothing changes, and a wider
screen scales by its height. A scheme with its own proportional panel scales by that panel's
height instead (not used here). IsProportional is `+0x98` bit 12 (`0x1fd900`); SetProportional
(`0x4cdfd0`) passes it to children, and SetParent (`0x4c49b0`) takes the parent's.

The pin (`0x4c95f0`): `pin_to_sibling` names a sibling. `pin_corner_to_sibling` (the panel's
corner) and `pin_to_sibling_corner` (the sibling's) are corner names, compared with case, or
else the value as an int. The corners in order (`0x1314f10`), with their place as fractions
of a panel's width and height (`0x1314f90`): `TOP_LEFT` (0, 0), `TOP_RIGHT` (1, 0),
`BOTTOM_LEFT` (0, 1), `BOTTOM_RIGHT` (1, 1), `TOP` (0.5, 0), `RIGHT` (1, 0.5), `BOTTOM`
(0.5, 1), `LEFT` (0, 0.5), `CENTER` (0.5, 0.5). The sibling is found by name (`0x4c4e20`)
when the pin is set and again when the panel is made ready for use (`0x4c3700`), and handed to
the VPanel (`+0x98` sibling, `+0xa0` own corner, `+0xa1` the sibling's; `0x52c210`).

VPanel's Solve (`0x52a570`), run for each panel and then its children:

- Unpinned, the position is `xpos`, `ypos`. Pinned, each axis is, in f32,
  `(int)((float)(int)(sibling size * sibling fraction + sibling position) - own size * own
  fraction)`, plus the offset as a 16-bit sum, where the sibling's position is its absolute
  one less the parent's. The offset is subtracted on x when the sibling's corner is
  `TOP_LEFT`, `BOTTOM_LEFT` or `LEFT`, and on y when it is `TOP_LEFT`, `TOP_RIGHT` or `TOP`:
  it moves the panel away from the sibling. So the settings menu's tab content, `ypos -128`
  pinned `TOP` to `TOP`, sits 128 below the top.
- The absolute position is that plus the parent's absolute position and inset, clamped to
  ±32767. A term `(float)(a - b) * c * (float)panel[+0x70]` is added on each axis (an
  animation; 0 here).
- The panel's rectangle is clamped into the parent's clip rectangle (less the parent's
  inset on the right and bottom). Its own clip rectangle is that, or the parent's when
  `clip` is off.

## RuiPanel and RuiButton

RuiPanel (vtable `0x1484080`; ApplySettings `0x938b10`, paint `0x938b00` at `+0x438`):

- ApplySettings: Panel's first, then the old instance is freed. `rui` names the element's
  asset (`0x720ea0`): it must start `ui/` (case ignored) and end `.rpak`, and is found by the
  name's GUID; otherwise the panel has no element. `clipRui`: missing or not 0 sets it.
- `ruiArgs`: the instance is made now (`0x937ef0`), then each key sets the argument of its
  name by the value's KeyValues type: a string tries a string argument (type 1), then four,
  three and two floats (types 8, 7, 6, parsed `%f %f %f %f`, `%f %f %f`, `%f %f`, set only when
  all parse); an integer tries int (4), then bool (3, not 0); a float tries float (5).
- The instance (`0x937ef0`, `0x720fc0`): made once, in draw group 0 with sort key 0 and no
  topology handle. Its resolution (`0x937e40`) is the panel's size times `1080 / tall`, `tall`
  being the surface's (`+0x1b0`), with the reciprocals.
- Paint: the topology is the panel's absolute position with its width across and its height
  down (two copies, `+0x290` and `+0x2c0`), set on the instance (`+0x58`); the resolution is
  set again. The argument named by the ConVar `ruiPanel_resArgName` ("actualRes") gets two
  floats from `0x201ce0` for the panel's size (not read). With `clipRui`, `clipRect` (four
  floats) gets the panel's clip rectangle less its position, over its size, then the clip
  rectangle's size times the element's own size (`+0x18`, `+0x1c`) over the panel's. Then the
  instance is queued for this paint (`0x71ff70`).

RuiButton (vtable `0x1485228`, its instance at `+0x6d0`; ApplySettings `0x938ee0`, paint
`0x938d80`):

- ApplySettings: the cursor priority 5, the instance from the settings as RuiPanel's
  (`0x938260`), then BaseModHybridButton's (`0x946bf0`, which runs Button's, `0x499450`).
  `behave_as_label` (default 0); with it, `ruiDefaultHeight` and `ruiFont` set the label's
  height and font.
- Paint: the button's text (`+0x780`) is localized (`0x7a1bf0`) into the `buttonText` string
  argument, empty when the text is; then as RuiPanel's paint.
- Button states (`0x949880`): a state's bit is set or cleared; that child group's children
  are shown or hidden; then every child of the Always group that has an instance gets the
  state's bool argument (`0x9388b0`), and RuiButton (`0x9390b0`) sets it on its own instance
  too. The arguments by state (`0x131a9d0`): 2 `isDisabled`, 3 `isFocused`, 4 `isSelected`,
  5 `isLocked`, 6 `isNew`; states 0 and 1 have none.
- A DialogListButton (the switch rows, `0x9456e0`) sets its value child's `buttonText` to the
  current choice's label and the ints `itemCount` and `selectedIndex`;
  with two choices, each choice button's `isSelected` and `buttonText`. Entering and leaving it
  (`0x94fc60`, `0x94fe00`) set `isFocused` on its value and Always children.

## ImagePanel and paint order

ImagePanel (vtable `0x137a100`; ApplySettings `0x4a9c00`, ApplySchemeSettings `0x4aa350`,
PaintBackground `0x4a94f0` at `+0x430`):

- ApplySettings reads `scaleImage`, `scaleAmount`, `tileImage`, `tileHorizontally` and
  `tileVertically` (both default to `tileImage`), `tileHorizontalOverride`,
  `tileVerticalOverride` (scaled by the screen's height over the surface's `+0x3b0` when
  proportional), `image` (SetImage `0x4a93e0` keeps the name), `frame`, `fillcolor`,
  `drawcolor` and `border`. A colour is `%d %d %d %d` with alpha 255 when left out; with fewer
  than three numbers it is a scheme colour's name (scheme `+0x28`).
- ApplySchemeSettings makes the image (scheme manager `+0x38`, GetImage `0x523a00`): a leading
  `material/` or `material\` is dropped (case kept), everything from `_gen.rpak` on is cut,
  and the image is kept by that name. Its texture is made with the surface's
  `CreateNewTextureID` (`+0x1a0`) and `DrawSetTextureFile` (`+0x140`, `0x52a150`). The menus'
  images are `txtr` assets named `texture/NAME.rpak` in `common_early.rpak` (found by GUID;
  how the surface builds that name is not traced). A name ending `.pic` is flagged.
- PaintBackground: the clip becomes the parent's clip rectangle (surface `+0x598`), restored
  after. A `fillcolor` with alpha fills the panel (`+0x68`, `+0x80`). The image takes the draw
  colour and position 0, 0; with `scaleImage` it is sized to the panel (or its own size times
  `scaleAmount` when that is above 0), painted, and its size put back. Without it, tiled or at
  its own size.

Paint order: VPanel's SetZPos (`0x52b6b0`) stores the `zpos` as 16 bits, then moves the panel
back past each sibling with a greater `zpos` and on past each with a smaller one, so children
end up in `zpos` order and, for equal ones, in the order they were made. A hidden panel paints
nothing, children included. A RuiPanel's paint queues its instance (`0x71ff70`) into a list
the surface draws; that it draws in place among the surface's own draws is assumed.

PaintTraverse (`0x4c4130`): a panel whose clip rectangle is empty (right not past left, or
bottom not past top) does not paint, and passes that on to its children, whose rectangles lie
inside it. Otherwise, in order: the border when enabled (`+0x98` bit 2) and its paint is
before the children's, PaintBackground (`+0x430`, bit 3), Paint (`+0x438`, bit 4), the
children (each only when visible), then the border after them and PostChildPaint (`+0x450`,
bit 5). The surface's alpha multiplier is the panel's alpha (`+0x204`) times the parent's
for the panel and its children.

## Input

The panel under the cursor (Panel's IsWithinTraverse `0x4c7fd0`, Panel vtable `+0x38`): none
unless the panel is visible (IPanel `+0xf8`) and takes mouse input (`+0x1b8`). Outside popups:
when the point is within the panel (`0x4c7f00`), its children from the last to the first
(skipping popups) are asked the same; the first that answers wins. Otherwise the panel
itself, unless `mouseEnabled` 0 set its flag (`+0x98` bit 15), which leaves its children
reachable. Within (`0x4c7f00`): with a poly shape, VPanel's IsWithin (`0x52b0e0`: the point
over the panel's absolute rectangle in 0 to 1 both ways, edges included, then inside every
edge of the shape); otherwise inside the panel's clip rectangle, left and top included, right
and bottom not.

Button states (SetButtonState `0x949880`, vtable `+0x9a8`; Recovered, "RuiPanel and RuiButton"):

- Made (`0x497820`): Always on.
- The cursor entering (`0x498450`, `+0x338`) repaints and takes the focus when the button does
  not have it, then sets Normal off, Focused on when enabled (off when not) and Disabled to
  not enabled. Taking the keyboard focus (`0x498650`, `+0x360`) sets the same three.
- The cursor leaving (`0x498500`, `+0x340`) disarms (`+0x8c8`), repaints, then, as the focus
  being lost (`0x497fc0`, `+0x368` and `+0x900`): Normal to enabled, Focused off, Disabled to
  not enabled.
- One button is the focused one (`0x0d4108c8`): taking the focus (`0x498040`, `+0x908`) gives
  the one before it `+0x900`, so moving onto another button returns the first to Normal.
- SetSelected (`0x497b30`, `+0x8f0`) keeps its own flag (`+0x320` bit 7) and sets Selected.

VGUI's fonts, for Label: the scheme's `Fonts` block names faces such as `Default` with a
`tall`, `weight`, `antialias` and flags, and `isproportional`. `sourcescheme.res`'s
`CustomFontFiles` loads `resource/*.vfont`, TrueType files with Valve's `VFONT1` trailer
(encrypted). `resource/fontfiletable.txt` (read at `0x5339b0`, section `FontFileTable`) remaps
face names by language; it is in neither the host's copy nor the guest's loose files.
`DefaultBoldFont`, which the subheaders use, is not defined in any scheme file read. The image
imports `AddFontMemResourceEx` and `ExtTextOutW` from GDI but no `CreateFont` or
`GetGlyphOutline`, so how the engine rasterizes glyphs is not known yet. None of this matters
for the menus: their text goes through RUI ("VGUI's text").

A RuiPanel is never the panel under the cursor itself: its constructor (`0x938950`) sets the
flag `mouseEnabled` 0 sets (`+0x98` bit 15), and Panel's ApplySettings only ever sets that
flag (`mouseEnabled` present and 0), never clears it. Its children can still be. RuiButton's
constructor leaves it unset.

The scripts' cursor (`GetCursorPosition`, `0x7a7d20`) is the game cursor (`0x22c75e0`), in
1920 × 1080 units whatever the screen: a mouse move puts it at the mouse (`0x6f0130`), each
axis `1920 / wide × x` and `1080 / tall × y` rounded to the nearest (`0x201ce0`), when it moved
by more than 0.15 units. Its bounds are `0x201cd0`: 1920 × 1080. `gameCursor_ModeActive` is 1 in
the image. `TEMP_CursorInElementBounds` (`_menu_utility.nut`) scales it back to the screen.

## Menu sounds

A menu's sound is a name to the surface's PlaySound (`0x5460a0`, surface vtable `+0x338`),
which hands it to the callback at surface `+0x10198` (set through `+0x610`; in the dump
`0x2823b0`, which calls the client's `0x5c2b20`). That warns on an empty name; otherwise it
queues the name (CSOM_AddEventToQueue, `0x95b480`) with position type 2, at the emitter
`0x255e292a` names, which is not read further, and runs it (`0x956660`, `0x954c60`).

A BaseModHybridButton (RuiButton among them) has ten sound slots, read by ApplySettings
(`0x946bf0`) from the keys in the table at `0x131aa60`, the block's or its template's, an
empty value included. Its constructor (`0x944b10`) sets each to `__invalid__`. Playing a slot
(`0x9499f0`): `__invalid__` plays the slot's default (`0x92d7b0`, slots 0 to 7 only), an
empty name nothing, any other name itself.

| Slot | Key | Default |
|---|---|---|
| 0 | `sound_back` | `UI_Menu_Back` |
| 1 | `sound_accept` | `UI_Menu_Accept` |
| 2 | `sound_invalid` | `Menu.Invalid` |
| 3 | `sound_countdown` | none |
| 4 | `sound_focus` | `UI_Menu_Focus` |
| 5 | `sound_click` | `Menu.Click` |
| 6 | `sound_deny` | `UI_Menu_Deny` |
| 7 | `sound_mutedeny` | `Menu.Mute.Deny` |
| 8, 9 | `sound_title_click1`, `sound_title_click2` | none |

- The cursor entering (`0x948f70`, vtable `+0x360`; read as the cursor entering because
  `+0x370` takes a mouse code, while "Input" below names `+0x338` for it and `+0x360` for the
  keyboard focus, so one reading is wrong): after Button's handler, when no panel
  holding the keyboard focus refuses (its `+0x238`, true for every panel here) and the
  button is enabled, slot 4 plays unless a flyout is open (`+0x484`, set only by the flyout
  code at `0x93bba1` and `0x93be5e`) or the button already holds the keyboard focus
  (`+0x230`).
- A mouse press (`0x945050`, `+0x370`): the right button opens a flyout and nothing else.
  Another button on an enabled button: on a DialogListButton (`style` 3, `+0x494`), the left
  button steps its choice by the side it is pressed on (`0x948d70` with 1 or 2), or plays slot
  6 when Locked; on any other button, unless `hasScriptSound` (`+0x470`), slot 6 when Locked
  (state bit 5), else slot 1.
- A DialogListButton's commands (`0x948300`, none while Locked): `DialogListSelect<n>` makes
  the choice and plays slot 1; `DialogListNext` and `DialogListPrev` play slot 1 when the
  choice moves and slot 2 when it lands where it started (`0x948d70`).
- The settings tabs' template `TabButtonSettings` has `sound_focus` `UI_Menu_Focus_Large` and
  `sound_accept` `UI_Menu_SettingsTab_Select`; the switches' `LeftButton` and `RightButton`
  (`ChoiceButtonAlways`) have `sound_accept` empty, so a pick sounds only through its list.

A SliderControl plays `UI_Menu_Focus` whenever the cursor enters it (`0x94f870`), and
`UI_Menu_Accept` when SetValue (`0x94dd90`) changes its value while not dragging (`+0x2d3`).
Its arrow keys (`0x94f160`) and tab switches by the shoulder keys (`_tabs.nut`'s
`tabLeftSound`, `tabRightSound`, both `UI_Menu_ApexTab_Select` unless a menu sets them) are
not modelled.

## VGUI's text

VGUI's text goes through RUI (found 2026-10-16): `rui_overrideVguiTextRendering` is 1 in the
image (flags `0x2`), and with it (and no `-tools` on the command line) TextImage's paint
(`0x4ff7b0`) does not draw glyphs from the surface's font pages; TextEntry's (`0x4f2d00`) does
the same for its lines. The font files (`.vfont`, `fontfiletable.txt`) feed only those pages.

The block a TextImage hands over (at `+0x340`, filled in its paint):

| Offset | What |
|---|---|
| `+0x340` | colour, four floats: the draw colour's bytes over 255, sRGB to linear (surface `+0x530`, `0x544700` through `0x270130`), alpha times the surface's alpha multiplier |
| `+0x350`, `+0x360`, `+0x370` | colours a `^RRGGBBAA` code switches to (`0x4ff4c0` writes `` `n `` for them) |
| `+0x380` | the clip: the TextImage's `+0x318` to `+0x324` (x, y, width, height) as floats |
| `+0x390` | position: the TextImage's `+0x310`, `+0x314` plus its own position |
| `+0x398` | height: `+0x330` times the 16:9 screen's height (surface `+0x1b0`) over 1080 in integers, at least `+0x334`; when 0, the font's tall (surface `+0x2c0`) |
| `+0x39c` | wrap width: the TextImage's width when wrapping, else `FLT_MAX` |
| `+0x3a4` | upper case (flag `0x20` of `+0x50`, Label's `allcaps`) |
| `+0x3a6` | face: `+0x32c` (Label's RUI font), else surface `+0x510`: `rui_defaultFontFace`'s |
| `+0x3a0`, `+0x3a8` | text alignment (0 here) and underline style (0) |

The text goes through `0x4ff4c0` (colour codes, `%+`, line breaks for wrapping) to surface
`+0x110` (`0x545860`), which turns it to UTF-8 and calls the immediate draw (pointer
`0xd410ab0`, `0x720570`) with `drawtext_vgui` (`drawtext_vgui_centered` when `+0x32a`). That
makes an instance of `ui/<name>.rpak` for the frame in the current draw context, whose size is
the viewport's pixels and whose topology a plane over it (`0x720100`), and sets `text`, `face`
(argument type 14, a u16), `pos`, `height`, `lineBreakWidth` (the element's width over the
instance's, times the wrap width), `color`, `rcpActualRes` (the context's reciprocal size),
`allCaps`, `clipRect`, `textAlign`, `underlineStyle` and `altColor1` to `altColor3`.

Label (vtable `0x137b380`; ApplySettings `0x4ad440`, ApplySchemeSettings `0x4acc20`,
PerformLayout `0x4ae010`, Paint `0x4abbc0`, content size `0x4ab3a0`, ComputeAlignment
`0x4ab9f0`) keeps a TextImage (vtable `0x138f1e0`, constructor `0x4fe4c0`, content size
`0x500540`):

- Made (`0x4aaa00`, `0x4ab2c0`): `west` alignment, no insets.
- ApplySettings: `labelText` (a `#TOKEN` localized), `ruiVisible`, `textAlignment` (by name,
  `north-west` 0 to `south-east` 8), `associate`, `dulltext`/`brighttext`, `font`, `xboxfont`,
  `fontHeight` (−1 none; sets the TextImage's `+0x330`), `centerwrap`, `auto_wide_tocontents`,
  `auto_tall_tocontents`, `wrap`, `noshortcutsyntax`, `textinsetx` (scaled with
  `use_proportional_insets`), `textinsety`, `allcaps`.
- ApplySchemeSettings: without a RUI font, `Label.RuiFont` (`DefaultRegularFont` in
  `basemodui_scheme.res`) through surface `+0x500` (`0x544470`: the face's slot, `0x2f5100`,
  else the default face's); without a height, `Label.RuiFontHeight` (26); the colours
  `Label.TextColor` (or Dull/Bright), `Label.DisabledFgColor1`/`2`, `Label.BgColor`; a
  `fgcolor_override` wins. Colours a scheme names come from its `Colors`.
- Content size (TextImage, `0x500540`): the text measured by surface `+0x2f8` (`0x543750`):
  `0x27b2b0` is the size in ems (`0x2f5190`) times the height, truncated. `0x2f5190` walks the
  UTF-8: each code point's advance plus its kerning after the one before, the widest line,
  the lines counted at each newline (one at the end not counted); `%%` a percent, `%...%`
  substituted as in the layout; `` ` `` with a digit skipped; an image its width over its
  height (a nine-slice span its left and right borders); an embedded element its width over
  its height; upper case through `towupper` (`0x11c331c`, `a` to `z` in the C locale).
- `auto_wide_tocontents`/`auto_tall_tocontents` (`0x4ae230`): the Label is sized to its content
  (`0x4ab3a0`): across, the inset plus the text; down, at least the inset plus the text.
- PerformLayout and Paint: the TextImage is the content's width, no wider than the panel less
  the inset; across by the alignment's column (west when the text is wider than the panel),
  down by its row; the inset added on the west, taken off on the east, and added down. The
  TextImage's position and clip are the panel's.
- RuiButton's content size with `behave_as_label` (`0x939100`): the label's text measured in
  its `ruiFont` (`HybridButton.RuiFont`'s face is for the button's own text) at the
  TextImage's height as is (surface `+0x300`, `0x543830`, not upper case), times the button's
  height over `ruiDefaultHeight` (`0x938ee0`).

`0x270130` (sRGB to linear, four lanes): below 0.04045 times 1 / 12.92, else
`((c + 0.055) / 1.055)^2.4` as the cube of the fourth power of a fifth root, which starts from
`0x4c2a6698` less the high half of the float's bits times `0x33333333` and takes three Newton
steps. The fourth lane's threshold is `FLT_MAX` and factor 1, so alpha passes through.

## Scroll panels

`_scroll_panel.gnut`, as a settings tab runs it (`ScrollPanel_InitPanel`,
`ScrollPanel_InitScrollBar`; active while the tab shows):

- The content panel's height becomes its `PanelBottom`'s `y` within it, when above 0; the
  content's and the panel's heights are taken then.
- A move by `value` (`UpdatePanelElements`): `listOffset` becomes `listOffset + value × 10`
  (`SCROLL_SPEED`), clamped to 0 to the content's height less the panel's, then not below 0;
  the content's `y` is minus that (`Hud_SetY` truncates). The scroll bar (`UpdateScrollBar`)
  shows, `handleOffset` the offset over the content's height and `handleFrac` the panel's
  height over the content's; hidden when the panel is as tall as the content or taller.
- The wheel: a notch is a move by 60 / 10, up negative (`MouseWheelUp`, `MouseWheelDown`).
- The handle: the left button going down with the cursor within the scroll bar's rectangle
  (edges included, the bar hidden or not) keeps the cursor's `y` and the offset
  (`ScrollHandlePress`); each frame while it is held, the offset goes back to the kept one and
  moves by the cursor's travel over the bar's height times the content's height (the travel in
  the cursor's 1080 units, the heights in pixels); its release ends it.
- Without the game cursor (`gameCursor_ModeActive` 0, or 2 with a gamepad), each frame scrolls
  the focused panel into view (`ScrollToFocusedPanel`).

## The engine's tab bodies

The Mouse/Keyboard and Video tabs' content is made by code (`InitControlsPCPanelForCode`,
`InitVideoPanelForCode` in the scripts): `CreateKeyBindingPanel` (native `0x7adec0`, maker
`0x786340`) and `CreateVideoOptionsPanel` (`0x7ade40`, `0x7864a0`; it wants a ScriptMenu
ancestor) each make a panel under the given parent with the given name (`ContentPanel`),
load the given file into it (`controls_pc.res`, `video.res` on PC), and make it ready. The
script then puts it at 0, 0, sizes it to its `PanelFrame` and hides it until the tab shows.

- KeyboardBindingsPanel (constructor `0x99f3a0`), a CNestedPanel: makes `listpanel_keybindlist`
  (a SectionedListPanel kind, vtable `0x147c758`) and `ruipanel_keybindlist` (a RuiPanel, which
  `controls_pc.res` then names a RuiButton without changing it), registers `ItemSelected`,
  reads `in_forceuser`, then applies `wide f0`, `tall f0` (`KeyBindingsPanelSettings.res`).
- VideoOptionsPanel (constructor `0x9a9d30`): finds its rows by name and fills their choices
  (labels at `0x14a1498` on; not ported), then applies `xpos 320`, `ypos 64`, `wide f0`, `tall
  f0` (`VideoOptionsPanelSettings.res`, ApplySettings `0x9abe20`).
- `f0` is the screen's size, as neither sets `proportionalToParent`; `PanelFrame` is `%100` of
  that wide (it is `proportionalToParent`) and 836 tall, so the panel ends as wide as the
  screen, clipped by the tab.

## The key bind list

`controls_pc.res`'s `listpanel_keybindlist` is made by KeyboardBindingsPanel's constructor
(`0x99f3a0`) as a VControlsListPanel (vtable `0x147c758`, over SectionedListPanel `0x138c548`);
`scripts/kb_act.lst` (in the guest's install; not in the host's copy until 2026-10-16) fills it
(`0x9a02c0`):

- Each line is two quoted strings, a binding and a description. A `"blank"` binding whose
  description does not start with `=` starts a section (AddSection `0x4e9550`: a CSectionHeader,
  a Label, with the description as its text) with three columns (AddColumnToSection
  `0x4e9c60`, the header localized): `Action` (`Action`, width 286, flags `0x44`), `Key1`
  (`#GameUI_Key1`, 128, `0x2c`) and `Key2` (`#GameUI_Key2`, 128, `0x2c`), the widths scaled when
  the panel is proportional. A `blank` with `=...` adds nothing. Any other line adds an item
  (`0x4ea010`): KeyValues `Item` with `Action` the description, `Binding` the command and the two
  key columns empty; each item's two key columns are marked editable (`+0x38b`, `+0x390`).
- ApplySettings (`0x4e9310`): `linespacing` (20 when missing or 0, scaled), `single_click_edit`
  (`+0x380`), `fontHeight` (`+0x384`, a float), `linePadding` (`+0x27c`, truncated).
- ApplySchemeSettings (`0x9264f0`): background `SectionedListPanel.BgColor`, border
  `ButtonDepressedBorder`, `JoystickDeadZone`, `MaxScrollVel`, font `Default`.
- A header (CSectionHeader vtable `0x138bc78`; ApplySchemeSettings `0x4e62b0`): text
  `SectionedListPanel.HeaderTextColor`, background `SectionedListPanelHeader.BgColor`, the
  divider `SectionedListPanel.DividerColor`; Paint (`0x4e63b0`) draws the Label, then the divider:
  a filled rectangle from (1, height − 2) to (width − 2, height − 1).
- An item (CItemButton vtable `0x138ce58`; ApplySchemeSettings `0x4e7270`): colours
  `SectionedListPanel.TextColor`, `BrightTextColor`, `SelectedTextColor`,
  `OutOfFocusSelectedTextColor`, `SelectedBgColor`, `OutOfFocusSelectedBgColor`,
  `MouseOverBgColor`, `ColumnBgColor`, `BgColor`. PerformLayout (`0x4e6b00`) makes a TextImage per
  column and places the columns left to right, each its width (or its text's), the first at
  6 with its width less 8, a centred one (flag 8) centred, a right-aligned one (`0x10`) at the
  far side, the others its width less 2; a `%name%` text for flag `0x20`. PaintBackground
  (`0x4e74a0`) with `single_click_edit`: each column (unless flag `0x40`) filled with
  `MouseOverBgColor` when it is under the cursor, else `ColumnBgColor`, the columns
  `linePadding` apart; otherwise the whole row by its state.
- LayoutPanels (`0x4e8b50`): a header is the first section header's font tall plus 7 (20
  without one); the rows start at `y` 5 (less the scroll bar's value while it shows), `x` 5,
  as wide as the list less 10 (and less the scroll bar's width while it shows). Per section,
  its header when headers show (`+0x374`), the header's height down; then each item of the
  section `linespacing` tall, `linespacing` plus `linePadding` down; then 8 more. The total is
  the content's height (plus the scroll value).
- KeyBindings_FillInCurrent (native `0x7ac530`, then `0x9a1370`): every item's key columns
  emptied (`0x9a0d50`), then for each button code 0 to `0x134` except `0x73` to `0x134` (the
  gamepad's; the keyboard's and mouse's are below), the bound command's item (`0x9a0870`, the
  first whose `Binding` matches with case folded) gets the key's name (input system `+0xc8`)
  while it has an empty key column (`0x9a0aa0`; the column below).
- The key names (ButtonCodeToString, input system `+0xc8`, `0x39f250`): for codes 1 to `0x72`
  the table at `0x1309708` (`0`..`9`, `a`..`z`, the keypad, punctuation, `ENTER` to `PAUSE`,
  the modifiers, the arrows, `F1`..`F12`, the toggles, `MOUSE1`..`MOUSE5`, `MWHEELUP`,
  `MWHEELDOWN`); StringToButtonCode (`+0xd0`, `0x39f2f0`) compares with case folded. A key's
  bind record is `0x20676ee0 + code × 0x28`: the binding at `+0`, the column it was bound into
  at `+0x25` (the N `settings.cfg` writes).
- The token table also has an entry per key name (`0x23f6a0`), its text the key's display
  string, so a key column's `%w%` draws the key's keycap.
- The fill (`0x9a1370`) puts each key into the column its record names (`0x9a09d0`), whenever
  the item has an empty column, through AddBinding (`0x9a0aa0`) without binding anything.
- AddBinding (`0x9a0aa0`): the key is first taken off every item that shows it but those
  binding the same command (`0x9a1040`); an item left with a Key2 that is another key moves it
  to Key1, bound again. When applying, the column's old key is unbound (`0x9a17e0`: `cmd1
  unbind "KEY"`, `cmd1 unbind_held "KEY"`) and the new one bound (`0x9a1470`: `cmd1 bind "KEY"
  "BINDING" "COLUMN"`, then `cmd1 bind_held "KEY" "HELD"` when the binding is a pair's tapped
  half, else `cmd1 unbind_held`). Every item binding the same command then shows the key in
  the column and not in its other. (It also calls `0x9a1040` with the column's name, `Key1` or
  `Key2`, as the key, which matches nothing.)
- Pairs: `KeyBindings_AddTappedHeldPair` in `panel_controls_pc.nut` (`weaponSelectOrdnance`
  with `+strafe`, `+scriptCommand4` with `+scriptCommand2`), compared byte for byte.
- A mouse press on an item (CItemButton `0x4e7ac0`): the item is selected; with
  `single_click_edit`, on a column (`0x4e7bc0`: within the item's clip rectangle down, within
  a column across, the columns `linePadding` apart; none for flag `0x40`) the left button sends
  the panel Enter, the right button `0x6d`, through the list (`0x4ea930`) to
  KeyboardBindingsPanel (`0x99f9c0`): Enter is `ChangeKey`, `0x6d` is `ClearKey`; then
  `UI_Menu_Accept` on an editable key column (`+0x38b`, bits 1 and 2 of `+0x390`).
- `ChangeKey`, not while capturing: the clicked column less one (Key1 or Key2; nothing for the
  action, or without `single_click_edit` Key1 when empty, else Key2 when empty, else the one
  `LastBoundColumn` is not) is the column to capture into (`+0x3f8`); the item becomes the one
  of interest (`+0x920`), StartCaptureMode (`0x926620`) starts the engine's key trap (`+0x608`),
  and `ruipanel_keybindlist` shows with `isVisible` and `keyName` the item's action. `ClearKey`:
  the column's key unbound and taken off every item.
- OnThink (`0x9a24f0`) while capturing: a key the trap caught (`+0x610`) goes to `0x9a22c0`.
  A gamepad's code is passed over (the trap starts again). Otherwise the capture ends:
  Escape, 0 or −1 play `UI_Menu_Back`; any other key goes into the column (Key1 instead of
  Key2 when Key1 is empty or that same key) through AddBinding, `LastBoundColumn` is set,
  `UI_Menu_Accept` plays; the overlay hides. The scripts' `UICodeCallback_KeyBindSet` and
  `UICodeCallback_KeyBindOverwritten` are called when they exist (not modelled).
- Delete (`0x9a2560`, not while capturing): each key column of the item of interest is cleared
  as `ClearKey` clears one; clearing Key1 moves Key2 up first, so only the first key goes.
- The wheel over the list (`0x4ea7c0`): the scroll bar's value less 60 a notch up. The
  scripts' own wheel handler scrolls the tab too, whatever is under the cursor.
- PaintBackground with `single_click_edit` (`0x4e74a0`): each column without flag `0x40`
  filled, `MouseOverBgColor` under the cursor while not capturing (`UI_Menu_Focus` when that
  column is a new editable one for the item, `+0x38c`), else `ColumnBgColor`. The columns'
  text (PerformLayout `0x4e6b00`): the first at 6, a centred one in its width, the widths
  added without the padding; `%%%s%%` for flag `0x20`; colour BrightTextColor for flag 4, else
  TextColor, Selected or OutOfFocusSelected on the selected item.
- The panel's `OnControlsPCPanel_Show` fills the list in; `OnControlsPCPanel_Hide` runs
  `SavePlayerSettings`.
- Not decompiled yet: the header font's tall at run time (`0x543280` reads the font manager's
  records, on the heap), what the list's `fontHeight` sets, the item text's vertical place, the
  scroll bar, and how `drawtext_vgui` clips its glyphs to `clipRect`.

## SliderControl

BaseModUI's SliderControl (vtable `0x148d608`; constructor `0x94d9b0`, ApplySettings
`0x94e570` at `+0x2f8`, ApplySchemeSettings `0x94ee50` at `+0x2f0`, PerformLayout `0x94f040`,
paint `0x950180`), an EditablePanel.

- A new panel (`0x4c2d50`) is at 0, 0 and 64 × 24, unscaled, with no pin corner (10) and no
  `autoResize`; RuiPanel's (`0x938950`) and SliderControl's constructors keep that size.
- The constructor makes the slider proportional, sets the range 0 to 1, the step 1, the value
  0.5 and the inset 0, and loads `Resource/UI/BaseModUI/SliderControl.res` (the install's
  `resource/ui/basemodui/slidercontrol.res`) into its children: `BtnDropButton`
  (`ui/settings_base_button`, `autoResize` 1, `pinCorner` 0), `LblSliderText`
  (`ui/settings_slider_label`, pinned right to right of `BtnDropButton`), `PrgValue`
  (`ui/settings_slider`) and `PnlDefaultMark` (`ui/settings_slider_default`), all RuiPanels.
- ApplySettings loads that file again, then Panel's ApplySettings, then the slider's own
  blocks through its build group (so `SldOpenMicSensitivity`'s `PrgValue` block, with
  `ui/settings_voice_slider`, wins). It finds the four children by name, reads `inverseFill` and
  `isValueClampedToStepSize` (each true when 1), `stepSize` (1), `minValue` (0), `maxValue`
  (100), putting the value back through SetValue, forced, after each bound; then
  `playlistVarName`, `gamemodeIdx`, `conCommand` (its ConVar; when it exists, SetValue of its
  float, forced), `conCommandDefault`, `showLabel` (`LblSliderText` shown when not 0, its
  `buttonText` emptied when it is a RuiPanel, its enabled state the slider's). Then the slider
  takes `BtnDropButton`'s height, its `y` moved up by half the difference (truncated), and the
  layout below runs.
- Layout (`0x94e240`, also at the end of `conCommand`'s setter and of PerformLayout):
  `PrgValue` at `x` = the slider's width + the inset − its width, `y` = half the slider's
  height − half its own (each halved as integers). `PnlDefaultMark` at
  `(int)(bar width × f + bar x − (int)(mark width / 2))` in f32, `y` 0, where `f` is the
  default of `conCommandDefault`'s ConVar, else of `conCommand`'s, else the maximum, as
  `(v − min) / (max − min)` clamped to 0 to 1 (a NaN to 0), then `1 − f` with `inverseFill`.
  Both are shown when the slider is enabled. Then the label's text.
- ApplySchemeSettings: the colours `SliderControl.MarkColor`, `MarkFocusColor`,
  `ForegroundColor`, `ForegroundFocusColor`, `BackgroundColor`, `BackgroundFocusColor` (for
  the mark and the bar), the inset `SliderControl.InsetX` (`atoi`, then scaled: −68 in
  `basemodui_scheme.res`'s `BaseSettings`) and `SliderControl.CursorPriority`.
- PerformLayout: EditablePanel's (`0x49ebc0`), which places each child with a pin corner or
  `autoResize` (below); dragging enabled (`+0x4b8`) without its helper; the layout above.
- AutoResize (`0x4c9d50`, from Panel's ApplySettings): `AutoResize` (0) and `PinCorner`
  (10). From the panel's position and size and its parent's size at that moment: the pinned
  offset is the panel's position, the unpinned one its far edge less the parent's size, per
  axis by the corner (0 top left, 1 top right, 2 bottom left, 3 bottom right);
  `PinnedCornerOffsetX`/`Y` and `UnpinnedCornerOffsetX`/`Y` replace them (scaled when
  proportional). EditablePanel's PerformLayout then puts such a child at its pinned offsets,
  with its far edge the parent's size plus the unpinned offset on each axis it resizes (1
  right, 2 down, 3 both), else its own size. `BtnDropButton`'s offsets are taken while it and
  the slider are both 64 wide, so it spans the slider.
- SetValue (`0x94dd90`): with `isValueClampedToStepSize` and a step, the value becomes
  `(float)(int)((double)(v / step) + 0.5) × step`; then `v < max ? v : max`, and the minimum
  unless that is above it, where `max <= v` gives the maximum. Not forced, the same value
  returns at once, and a new one plays `UI_Menu_Accept` unless the slider is being dragged.
  The value is kept (a playlist variable is set instead when `playlistVarName` names one),
  then `PrgValue`'s `progress` is `(value − min) / (max − min)` (`1 −` that with `inverseFill`),
  the ConVar's SetValue takes the value as a float, the label is set, and a change is
  signalled.
- The label (`0x94ff80`), by `showLabel`: 1 `%d` of the ConVar's int, 2 `%.1f` of its float,
  3 `%d%%` of `(int)(float × 100)` in f32; without a ConVar, the number handed in (the
  fraction from SetValue, the value from the layout). Any other: empty. It becomes
  `LblSliderText`'s `buttonText`.
- Paint: when the ConVar's float differs from the value, SetValue of it, forced; so a ConVar
  out of the range is put back into it while the slider paints.
- The cursor entering (`0x94fc10`) highlights (`0x94fc60`): `BtnDropButton` navigated to
  (it takes the focus, `0x4d3460`; with a gamepad active, RequestFocus instead) with
  `isFocused` set on its instance; the mark's and the bar's focus colours; `isFocused` on
  `PrgValue`'s instance. Leaving (`0x94fc30`) undoes it (`0x94fe00`). Losing the focus
  (`0x94f9b0`) does too, unless dragging. Taking it (`0x94f870`) plays `UI_Menu_Focus`.
- The mouse: a press on the slider reaches its drag start (`+0x670`, `0x94f600`) through
  Panel's press (`0x4d2db0`), as dragging is enabled; it takes the cursor's moves from then on
  (`0x17386c8`, which `0x4c5290` sends to `+0x678`, `0x94f6f0`). Both set the value from the
  cursor: when dragging already, or with the cursor within `PrgValue`'s absolute rectangle
  (edges included) and the bar wider than 0, `f` = `(cursor x − bar x) / bar width` clamped to
  0 to 1 (`1 − f` with `inverseFill`), SetValue of `(max − min) × f + min`, not forced; then
  dragging. The release (`+0x680`, `0x94f710`) ends the drag, and when the cursor is off the
  bar, the slider loses the focus.
- The arrow keys (`0x94f160`): left and right step the value by `stepSize` (the other way with
  `inverseFill`), up and down navigate, each playing `Menu.Focus`; not ported.
- SetEnabled (`0x94dd00`): `BtnDropButton` and `LblSliderText` take it, the bar and the mark
  show only when enabled.

---
title: "disabledFlag"
path: /documentation/coregraphics/cgdisplaychangesummaryflags/disabledflag
url: https://developer.apple.com/documentation/coregraphics/cgdisplaychangesummaryflags/disabledflag
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# disabledFlag

*Type Property*

The display has been disabled.

**Availability:** Mac Catalyst, macOS

```swift
static var disabledFlag: CGDisplayChangeSummaryFlags { get }
```

## See Also

### Constants

- [`beginConfigurationFlag`](beginconfigurationflag.md) — The display configuration is about to change.
- [`movedFlag`](movedflag.md) — The location of the upper-left corner of the display in the global display coordinate space has changed.
- [`setMainFlag`](setmainflag.md) — The display is now the main display.
- [`setModeFlag`](setmodeflag.md) — The display mode has changed.
- [`addFlag`](addflag.md) — The display has been added to the active display list.
- [`removeFlag`](removeflag.md) — The display has been removed from the active display list.
- [`enabledFlag`](enabledflag.md) — The display has been enabled.
- [`mirrorFlag`](mirrorflag.md) — The display is now mirroring another display.
- [`unMirrorFlag`](unmirrorflag.md) — The display is no longer mirroring another display.
- [`desktopShapeChangedFlag`](desktopshapechangedflag.md)

---
title: "setModeFlag"
path: /documentation/coregraphics/cgdisplaychangesummaryflags/setmodeflag
url: https://developer.apple.com/documentation/coregraphics/cgdisplaychangesummaryflags/setmodeflag
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# setModeFlag

*Type Property*

The display mode has changed.

**Availability:** Mac Catalyst, macOS

```swift
static var setModeFlag: CGDisplayChangeSummaryFlags { get }
```

## See Also

### Constants

- [`beginConfigurationFlag`](beginconfigurationflag.md) — The display configuration is about to change.
- [`movedFlag`](movedflag.md) — The location of the upper-left corner of the display in the global display coordinate space has changed.
- [`setMainFlag`](setmainflag.md) — The display is now the main display.
- [`addFlag`](addflag.md) — The display has been added to the active display list.
- [`removeFlag`](removeflag.md) — The display has been removed from the active display list.
- [`enabledFlag`](enabledflag.md) — The display has been enabled.
- [`disabledFlag`](disabledflag.md) — The display has been disabled.
- [`mirrorFlag`](mirrorflag.md) — The display is now mirroring another display.
- [`unMirrorFlag`](unmirrorflag.md) — The display is no longer mirroring another display.
- [`desktopShapeChangedFlag`](desktopshapechangedflag.md)

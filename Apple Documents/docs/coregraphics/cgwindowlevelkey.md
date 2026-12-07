---
title: "CGWindowLevelKey"
path: /documentation/coregraphics/cgwindowlevelkey
url: https://developer.apple.com/documentation/coregraphics/cgwindowlevelkey
kind: enum
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGWindowLevelKey

*Enumeration*

Keys that represent the standard window levels in macOS. Quartz includes these keys to support application frameworks like Cocoa. Applications do not need to use them directly.

**Availability:** Mac Catalyst, macOS

```swift
enum CGWindowLevelKey
```

## Topics

### Constants

- [`CGWindowLevelKey.baseWindow`](cgwindowlevelkey/basewindow.md)
- [`CGWindowLevelKey.minimumWindow`](cgwindowlevelkey/minimumwindow.md)
- [`CGWindowLevelKey.desktopWindow`](cgwindowlevelkey/desktopwindow.md)
- [`CGWindowLevelKey.backstopMenu`](cgwindowlevelkey/backstopmenu.md)
- [`CGWindowLevelKey.normalWindow`](cgwindowlevelkey/normalwindow.md)
- [`CGWindowLevelKey.floatingWindow`](cgwindowlevelkey/floatingwindow.md)
- [`CGWindowLevelKey.tornOffMenuWindow`](cgwindowlevelkey/tornoffmenuwindow.md)
- [`CGWindowLevelKey.dockWindow`](cgwindowlevelkey/dockwindow.md)
- [`CGWindowLevelKey.mainMenuWindow`](cgwindowlevelkey/mainmenuwindow.md)
- [`CGWindowLevelKey.statusWindow`](cgwindowlevelkey/statuswindow.md)
- [`CGWindowLevelKey.modalPanelWindow`](cgwindowlevelkey/modalpanelwindow.md)
- [`CGWindowLevelKey.popUpMenuWindow`](cgwindowlevelkey/popupmenuwindow.md)
- [`CGWindowLevelKey.draggingWindow`](cgwindowlevelkey/draggingwindow.md)
- [`CGWindowLevelKey.screenSaverWindow`](cgwindowlevelkey/screensaverwindow.md)
- [`CGWindowLevelKey.maximumWindow`](cgwindowlevelkey/maximumwindow.md)
- [`CGWindowLevelKey.overlayWindow`](cgwindowlevelkey/overlaywindow.md)
- [`CGWindowLevelKey.helpWindow`](cgwindowlevelkey/helpwindow.md)
- [`CGWindowLevelKey.utilityWindow`](cgwindowlevelkey/utilitywindow.md)
- [`CGWindowLevelKey.desktopIconWindow`](cgwindowlevelkey/desktopiconwindow.md)
- [`CGWindowLevelKey.cursorWindow`](cgwindowlevelkey/cursorwindow.md)
- [`CGWindowLevelKey.assistiveTechHighWindow`](cgwindowlevelkey/assistivetechhighwindow.md)
- [`CGWindowLevelKey.numberOfWindowLevelKeys`](cgwindowlevelkey/numberofwindowlevelkeys.md)

### Initializers

- [`init(rawValue:)`](cgwindowlevelkey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`CGCaptureOptions`](cgcaptureoptions.md) — Configuration parameters that are used when capturing displays.
- [`CGColorConversionInfoTransformType`](cgcolorconversioninfotransformtype.md) — Constants describing how a color conversion uses color spaces.
- [`CGColorRenderingIntent`](cgcolorrenderingintent.md) — Handling options for colors that are not located within the destination color space of a graphics context.
- [`CGConfigureOption`](cgconfigureoption.md) — The scope of the changes in a display configuration transaction.
- [`CGDisplayChangeSummaryFlags`](cgdisplaychangesummaryflags.md) — The configuration parameters that are passed to a display reconfiguration callback function.
- [`CGDisplayStreamFrameStatus`](cgdisplaystreamframestatus.md) — Describes a frame update event.
- [`CGDisplayStreamUpdateRectType`](cgdisplaystreamupdaterecttype.md) — Use these constants to determine which rectangles your app is interested in.
- [`CGError`](cgerror.md) — A uniform type for result codes returned by functions in Core Graphics.
- [`CGEventField`](cgeventfield.md) — Constants used as keys to access specialized fields in low-level events.
- [`CGEventFilterMask`](cgeventfiltermask.md) — Specify masks for classes of low-level events that can be filtered during event suppression states.
- [`CGEventFlags`](cgeventflags.md) — Constants that indicate the modifier key state at the time an event is created, as well as other event-related states.
- [`CGEventMouseSubtype`](cgeventmousesubtype.md) — Constants used with the [`CGEventField.mouseEventSubtype`](cgeventfield/mouseeventsubtype.md) event field.
- [`CGEventSourceStateID`](cgeventsourcestateid.md) — Constants that specify the possible source states of an event source.
- [`CGEventSuppressionState`](cgeventsuppressionstate.md) — Specify the event suppression states that can occur after posting an event.
- [`CGEventTapLocation`](cgeventtaplocation.md) — Constants that specify possible tapping points for events.

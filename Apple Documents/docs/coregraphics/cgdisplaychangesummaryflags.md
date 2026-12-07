---
title: "CGDisplayChangeSummaryFlags"
path: /documentation/coregraphics/cgdisplaychangesummaryflags
url: https://developer.apple.com/documentation/coregraphics/cgdisplaychangesummaryflags
kind: struct
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGDisplayChangeSummaryFlags

*Structure*

The configuration parameters that are passed to a display reconfiguration callback function.

**Availability:** Mac Catalyst, macOS

```swift
struct CGDisplayChangeSummaryFlags
```

## Overview

For information about how these constants are used, see the callback [`CGDisplayReconfigurationCallBack`](cgdisplayreconfigurationcallback.md).

## Topics

### Constants

- [`beginConfigurationFlag`](cgdisplaychangesummaryflags/beginconfigurationflag.md) — The display configuration is about to change.
- [`movedFlag`](cgdisplaychangesummaryflags/movedflag.md) — The location of the upper-left corner of the display in the global display coordinate space has changed.
- [`setMainFlag`](cgdisplaychangesummaryflags/setmainflag.md) — The display is now the main display.
- [`setModeFlag`](cgdisplaychangesummaryflags/setmodeflag.md) — The display mode has changed.
- [`addFlag`](cgdisplaychangesummaryflags/addflag.md) — The display has been added to the active display list.
- [`removeFlag`](cgdisplaychangesummaryflags/removeflag.md) — The display has been removed from the active display list.
- [`enabledFlag`](cgdisplaychangesummaryflags/enabledflag.md) — The display has been enabled.
- [`disabledFlag`](cgdisplaychangesummaryflags/disabledflag.md) — The display has been disabled.
- [`mirrorFlag`](cgdisplaychangesummaryflags/mirrorflag.md) — The display is now mirroring another display.
- [`unMirrorFlag`](cgdisplaychangesummaryflags/unmirrorflag.md) — The display is no longer mirroring another display.
- [`desktopShapeChangedFlag`](cgdisplaychangesummaryflags/desktopshapechangedflag.md)

### Initializers

- [`init(rawValue:)`](cgdisplaychangesummaryflags/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`CGCaptureOptions`](cgcaptureoptions.md) — Configuration parameters that are used when capturing displays.
- [`CGColorConversionInfoTransformType`](cgcolorconversioninfotransformtype.md) — Constants describing how a color conversion uses color spaces.
- [`CGColorRenderingIntent`](cgcolorrenderingintent.md) — Handling options for colors that are not located within the destination color space of a graphics context.
- [`CGConfigureOption`](cgconfigureoption.md) — The scope of the changes in a display configuration transaction.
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
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.

---
title: "CGDisplayStreamUpdateRectType"
path: /documentation/coregraphics/cgdisplaystreamupdaterecttype
url: https://developer.apple.com/documentation/coregraphics/cgdisplaystreamupdaterecttype
kind: enum
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGDisplayStreamUpdateRectType

*Enumeration*

Use these constants to determine which rectangles your app is interested in.

**Availability:** Mac Catalyst, macOS

```swift
enum CGDisplayStreamUpdateRectType
```

## Topics

### Constants

- [`CGDisplayStreamUpdateRectType.refreshedRects`](cgdisplaystreamupdaterecttype/refreshedrects.md) — The rectangles for the portions of the display that were redrawn.
- [`CGDisplayStreamUpdateRectType.movedRects`](cgdisplaystreamupdaterecttype/movedrects.md) — The rectangles for the portions of the display that were simply moved from one part of the display to another.
- [`CGDisplayStreamUpdateRectType.dirtyRects`](cgdisplaystreamupdaterecttype/dirtyrects.md) — The union of both rectangles that were redrawn and rectangles that were moved.
- [`CGDisplayStreamUpdateRectType.reducedDirtyRects`](cgdisplaystreamupdaterecttype/reduceddirtyrects.md) — The union is calculated and then simplified. This reduces the number of rectangles returned to your app, but it may report some pixels that were not actually changed.

### Initializers

- [`init(rawValue:)`](cgdisplaystreamupdaterecttype/init(rawvalue_)~856649.md)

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
- [`CGError`](cgerror.md) — A uniform type for result codes returned by functions in Core Graphics.
- [`CGEventField`](cgeventfield.md) — Constants used as keys to access specialized fields in low-level events.
- [`CGEventFilterMask`](cgeventfiltermask.md) — Specify masks for classes of low-level events that can be filtered during event suppression states.
- [`CGEventFlags`](cgeventflags.md) — Constants that indicate the modifier key state at the time an event is created, as well as other event-related states.
- [`CGEventMouseSubtype`](cgeventmousesubtype.md) — Constants used with the [`CGEventField.mouseEventSubtype`](cgeventfield/mouseeventsubtype.md) event field.
- [`CGEventSourceStateID`](cgeventsourcestateid.md) — Constants that specify the possible source states of an event source.
- [`CGEventSuppressionState`](cgeventsuppressionstate.md) — Specify the event suppression states that can occur after posting an event.
- [`CGEventTapLocation`](cgeventtaplocation.md) — Constants that specify possible tapping points for events.
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.

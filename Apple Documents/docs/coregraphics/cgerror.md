---
title: "CGError"
path: /documentation/coregraphics/cgerror
url: https://developer.apple.com/documentation/coregraphics/cgerror
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGError

*Enumeration*

A uniform type for result codes returned by functions in Core Graphics.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGError
```

## Topics

### Constants

- [`CGError.cannotComplete`](cgerror/cannotcomplete.md) — The requested operation is inappropriate for the parameters passed in, or the current system state.
- [`CGError.failure`](cgerror/failure.md) — A general failure occurred.
- [`CGError.illegalArgument`](cgerror/illegalargument.md) — One or more of the parameters passed to a function are invalid. Check for `NULL` pointers.
- [`CGError.invalidConnection`](cgerror/invalidconnection.md) — The parameter representing a connection to the window server is invalid.
- [`CGError.invalidContext`](cgerror/invalidcontext.md) — The `CPSProcessSerNum` or context identifier parameter is not valid.
- [`CGError.invalidOperation`](cgerror/invalidoperation.md) — The requested operation is not valid for the parameters passed in, or the current system state.
- [`CGError.noneAvailable`](cgerror/noneavailable.md) — The requested operation could not be completed as the indicated resources were not found.
- [`CGError.notImplemented`](cgerror/notimplemented.md) — Return value from obsolete function stubs present for binary compatibility, but not typically called.
- [`CGError.rangeCheck`](cgerror/rangecheck.md) — A parameter passed in has a value that is inappropriate, or which does not map to a useful operation or value.
- [`CGError.success`](cgerror/success.md) — The requested operation was completed successfully.
- [`CGError.typeCheck`](cgerror/typecheck.md) — A data type or token was encountered that did not match the expected type or token.

### Initializers

- [`init(rawValue:)`](cgerror/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Enumerations

- [`CGCaptureOptions`](cgcaptureoptions.md) — Configuration parameters that are used when capturing displays.
- [`CGColorConversionInfoTransformType`](cgcolorconversioninfotransformtype.md) — Constants describing how a color conversion uses color spaces.
- [`CGColorRenderingIntent`](cgcolorrenderingintent.md) — Handling options for colors that are not located within the destination color space of a graphics context.
- [`CGConfigureOption`](cgconfigureoption.md) — The scope of the changes in a display configuration transaction.
- [`CGDisplayChangeSummaryFlags`](cgdisplaychangesummaryflags.md) — The configuration parameters that are passed to a display reconfiguration callback function.
- [`CGDisplayStreamFrameStatus`](cgdisplaystreamframestatus.md) — Describes a frame update event.
- [`CGDisplayStreamUpdateRectType`](cgdisplaystreamupdaterecttype.md) — Use these constants to determine which rectangles your app is interested in.
- [`CGEventField`](cgeventfield.md) — Constants used as keys to access specialized fields in low-level events.
- [`CGEventFilterMask`](cgeventfiltermask.md) — Specify masks for classes of low-level events that can be filtered during event suppression states.
- [`CGEventFlags`](cgeventflags.md) — Constants that indicate the modifier key state at the time an event is created, as well as other event-related states.
- [`CGEventMouseSubtype`](cgeventmousesubtype.md) — Constants used with the [`CGEventField.mouseEventSubtype`](cgeventfield/mouseeventsubtype.md) event field.
- [`CGEventSourceStateID`](cgeventsourcestateid.md) — Constants that specify the possible source states of an event source.
- [`CGEventSuppressionState`](cgeventsuppressionstate.md) — Specify the event suppression states that can occur after posting an event.
- [`CGEventTapLocation`](cgeventtaplocation.md) — Constants that specify possible tapping points for events.
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.

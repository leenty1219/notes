---
title: "CGImageByteOrderInfo"
path: /documentation/coregraphics/cgimagebyteorderinfo
url: https://developer.apple.com/documentation/coregraphics/cgimagebyteorderinfo
kind: enum
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGImageByteOrderInfo

*Enumeration*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum CGImageByteOrderInfo
```

## Topics

### Constants

- [`CGImageByteOrderInfo.order16Big`](cgimagebyteorderinfo/order16big.md)
- [`CGImageByteOrderInfo.order16Little`](cgimagebyteorderinfo/order16little.md)
- [`CGImageByteOrderInfo.order32Big`](cgimagebyteorderinfo/order32big.md)
- [`CGImageByteOrderInfo.order32Little`](cgimagebyteorderinfo/order32little.md)
- [`CGImageByteOrderInfo.orderMask`](cgimagebyteorderinfo/ordermask.md) *(deprecated)*
- [`CGImageByteOrderInfo.orderDefault`](cgimagebyteorderinfo/orderdefault.md)

### Initializers

- [`init(rawValue:)`](cgimagebyteorderinfo/init(rawvalue_)~856649.md)

### Type Properties

- [`order16Host`](cgimagebyteorderinfo/order16host.md)
- [`order32Host`](cgimagebyteorderinfo/order32host.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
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

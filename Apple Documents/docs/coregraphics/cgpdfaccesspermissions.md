---
title: "CGPDFAccessPermissions"
path: /documentation/coregraphics/cgpdfaccesspermissions
url: https://developer.apple.com/documentation/coregraphics/cgpdfaccesspermissions
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFAccessPermissions

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGPDFAccessPermissions
```

## Topics

### Initializers

- [`init(rawValue:)`](cgpdfaccesspermissions/init(rawvalue_)~856649.md)

### Type Properties

- [`allowsCommenting`](cgpdfaccesspermissions/allowscommenting.md)
- [`allowsContentAccessibility`](cgpdfaccesspermissions/allowscontentaccessibility.md)
- [`allowsContentCopying`](cgpdfaccesspermissions/allowscontentcopying.md)
- [`allowsDocumentAssembly`](cgpdfaccesspermissions/allowsdocumentassembly.md)
- [`allowsDocumentChanges`](cgpdfaccesspermissions/allowsdocumentchanges.md)
- [`allowsFormFieldEntry`](cgpdfaccesspermissions/allowsformfieldentry.md)
- [`allowsHighQualityPrinting`](cgpdfaccesspermissions/allowshighqualityprinting.md)
- [`allowsLowQualityPrinting`](cgpdfaccesspermissions/allowslowqualityprinting.md)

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

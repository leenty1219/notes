---
title: "CGEventTapLocation"
path: /documentation/coregraphics/cgeventtaplocation
url: https://developer.apple.com/documentation/coregraphics/cgeventtaplocation
kind: enum
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGEventTapLocation

*Enumeration*

Constants that specify possible tapping points for events.

**Availability:** Mac Catalyst, macOS

```swift
enum CGEventTapLocation
```

## Overview

In addition to the three tapping points described above, an event tap may also be placed where annotated events are delivered to a specific application. For more information, see the function [`tapCreateForPSN(processSerialNumber:place:options:eventsOfInterest:callback:userInfo:)`](cgevent/tapcreateforpsn(processserialnumber_place_options_eventsofinterest_callback_userinfo_)~a7506a.md).

## Topics

### Constants

- [`CGEventTapLocation.cghidEventTap`](cgeventtaplocation/cghideventtap.md) — Specifies that an event tap is placed at the point where HID system events enter the window server.
- [`CGEventTapLocation.cgSessionEventTap`](cgeventtaplocation/cgsessioneventtap.md) — Specifies that an event tap is placed at the point where HID system and remote control events enter a login session.
- [`CGEventTapLocation.cgAnnotatedSessionEventTap`](cgeventtaplocation/cgannotatedsessioneventtap.md) — Specifies that an event tap is placed at the point where session events have been annotated to flow to an application.

### Initializers

- [`init(rawValue:)`](cgeventtaplocation/init(rawvalue_)~856649.md)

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
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.

---
title: "Core Graphics Enumerations"
path: /documentation/coregraphics/core-graphics-enumerations
url: https://developer.apple.com/documentation/coregraphics/core-graphics-enumerations
kind: collectionGroup
module: Core Graphics
---

# Core Graphics Enumerations

*API Collection*

## Topics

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
- [`CGEventTapOptions`](cgeventtapoptions.md) — Constants that specify whether a new event tap is an active filter or a passive listener.
- [`CGEventTapPlacement`](cgeventtapplacement.md) — Constants that specify where a new event tap is inserted into the list of active event taps.
- [`CGEventType`](cgeventtype.md) — Constants that specify the different types of input events.
- [`CGGesturePhase`](cggesturephase.md)
- [`CGGlyphDeprecatedEnum`](cgglyphdeprecatedenum.md)
- [`CGImageByteOrderInfo`](cgimagebyteorderinfo.md)
- [`CGMomentumScrollPhase`](cgmomentumscrollphase.md)
- [`CGMouseButton`](cgmousebutton.md) — Constants that specify buttons on a one, two, or three-button mouse.
- [`CGScreenUpdateOperation`](cgscreenupdateoperation.md) — Types of screen-update operations.
- [`CGScrollEventUnit`](cgscrolleventunit.md) — Constants that specify the unit of measurement for a scrolling event.
- [`CGScrollPhase`](cgscrollphase.md)
- [`CGWindowBackingType`](cgwindowbackingtype.md) — The data type used to specify the backing option for a given window.
- [`CGWindowImageOption`](cgwindowimageoption.md) — The data type to use to specify the type of image to be generated for a window.
- [`CGWindowLevelKey`](cgwindowlevelkey.md) — Keys that represent the standard window levels in macOS. Quartz includes these keys to support application frameworks like Cocoa. Applications do not need to use them directly.
- [`CGWindowListOption`](cgwindowlistoption.md) — The data type used to specify the options for gathering a list of windows.
- [`CGWindowSharingType`](cgwindowsharingtype.md) — The data type used to specify the sharing mode used by a window.
- [`CGImagePixelFormatInfo`](cgimagepixelformatinfo.md)
- [`CGLineCap`](cglinecap.md) — Styles for rendering the endpoint of a stroked line.
- [`CGLineJoin`](cglinejoin.md) — Junction types for stroked lines.
- [`CGPDFAccessPermissions`](cgpdfaccesspermissions.md)
- [`CGPDFTagType`](cgpdftagtype.md)
- [`CGTextEncoding`](cgtextencoding.md) — Text encodings for fonts.
- [`CGToneMapping`](cgtonemapping.md)
- [`CGPathFillRule`](cgpathfillrule.md) — Rules for determining which regions are interior to a path, used by the [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) and [`clip(using:)`](cgcontext/clip(using_)~38d95c.md) methods.

## See Also

### Reference

- [Core Graphics Structures](core-graphics-structures.md)
- [Core Graphics Constants](core-graphics-constants.md)
- [Core Graphics Functions](core-graphics-functions.md)
- [Core Graphics Data Types](core-graphics-data-types.md)

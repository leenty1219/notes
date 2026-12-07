---
title: "CTFontStylisticClass"
path: /documentation/coretext/ctfontstylisticclass
url: https://developer.apple.com/documentation/coretext/ctfontstylisticclass
kind: struct
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontStylisticClass

*Structure*

The stylistic class values of the font.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CTFontStylisticClass
```

## Overview

`CTFontStylisticClass` identifies certain stylistic qualities of the font. These values correspond closely to the font class values in the OpenType OS/2 table. The class values are bundled in the upper four bits of the [`CTFontSymbolicTraits`](ctfontsymbolictraits.md) and can be obtained via [`classMaskTrait`](ctfontsymbolictraits/classmasktrait.md).

## Topics

### Initializers

- [`init(rawValue:)`](ctfontstylisticclass/init(rawvalue_)~856649.md) — Creates a stylistic class structure with the specified raw value.

### Stylistic Classes

- [`classOldStyleSerifs`](ctfontstylisticclass/classoldstyleserifs.md) — A font style based on the Latin printing style of the 15th to 17th century.
- [`classTransitionalSerifs`](ctfontstylisticclass/classtransitionalserifs.md) — A font style based on the Latin printing style of the 18th to 19th century.
- [`classModernSerifs`](ctfontstylisticclass/classmodernserifs.md) — A font style based on the Latin printing style of the 20th century.
- [`classClarendonSerifs`](ctfontstylisticclass/classclarendonserifs.md) — A font style variation of the Oldstyle Serifs and the Transitional Serifs.
- [`classSlabSerifs`](ctfontstylisticclass/classslabserifs.md) — A font style characterized by serifs with a square transition between the strokes and the serifs (no brackets).
- [`classFreeformSerifs`](ctfontstylisticclass/classfreeformserifs.md) — A font style that includes serifs but expresses a design freedom that doesn’t generally fit within the other serif design classifications.
- [`classSansSerif`](ctfontstylisticclass/classsansserif.md) — A font style that includes most basic letter forms (excluding Scripts and Ornamentals) that do not have serifs on the strokes.
- [`classOrnamentals`](ctfontstylisticclass/classornamentals.md) — A font style that includes highly decorated or stylized character shapes such as those typically used in headlines.
- [`classScripts`](ctfontstylisticclass/classscripts.md) — A font style among those typefaces designed to simulate handwriting.
- [`classSymbolic`](ctfontstylisticclass/classsymbolic.md) — A generally design-independent font style.

### Deprecated Constants

- [`oldStyleSerifsClass`](ctfontstylisticclass/oldstyleserifsclass.md) — The font’s style is based on the Latin printing style of the 15th to 17th century. *(deprecated)*
- [`transitionalSerifsClass`](ctfontstylisticclass/transitionalserifsclass.md) — The font’s style is based on the Latin printing style of the 18th to 19th century. *(deprecated)*
- [`modernSerifsClass`](ctfontstylisticclass/modernserifsclass.md) — The font’s style is based on the Latin printing style of the 20th century. *(deprecated)*
- [`clarendonSerifsClass`](ctfontstylisticclass/clarendonserifsclass.md) — The font’s style is a variation of the Oldstyle Serifs and the Transitional Serifs. *(deprecated)*
- [`slabSerifsClass`](ctfontstylisticclass/slabserifsclass.md) — The font’s style is characterized by serifs with a square transition between the strokes and the serifs (no brackets). *(deprecated)*
- [`freeformSerifsClass`](ctfontstylisticclass/freeformserifsclass.md) — The font’s style includes serifs but expresses a design freedom that doesn’t generally fit within the other serif design classifications. *(deprecated)*
- [`sansSerifClass`](ctfontstylisticclass/sansserifclass.md) — The font’s style includes most basic letter forms (excluding Scripts and Ornamentals) that do not have serifs on the strokes. *(deprecated)*
- [`ornamentalsClass`](ctfontstylisticclass/ornamentalsclass.md) — The font’s style includes highly decorated or stylized character shapes such as those typically used in headlines. *(deprecated)*
- [`scriptsClass`](ctfontstylisticclass/scriptsclass.md) — The font’s style is among those typefaces designed to simulate handwriting. *(deprecated)*
- [`symbolicClass`](ctfontstylisticclass/symbolicclass.md) — The font’s style is generally design independent. *(deprecated)*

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

### Accessing Font Traits

- [Font Traits](font-traits.md) — The keys for accessing font traits from a font descriptor.
- [Font Class Mask Shift Constants](font-class-mask-shift-constants.md) — These constants represent the font class mask shift.
- [`CTFontSymbolicTraits`](ctfontsymbolictraits.md) — The symbolic representation of stylistic font attributes.

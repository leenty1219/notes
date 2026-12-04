---
title: "CTFontCollectionCopyOptions"
path: /documentation/coretext/ctfontcollectioncopyoptions
url: https://developer.apple.com/documentation/coretext/ctfontcollectioncopyoptions
kind: struct
module: Core Text
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# CTFontCollectionCopyOptions

*Structure*

Option bits for use with CTFontCollectionCopyFontAttribute(s).

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
struct CTFontCollectionCopyOptions
```

## Topics

### Constants

- [`standardSort`](ctfontcollectioncopyoptions/standardsort.md) — Passing this option indicates that the return values should be sorted in standard UI order, suitable for display to the user. This is the same sorting behavior used by `NSFontPanel` and Font Book.
- [`unique`](ctfontcollectioncopyoptions/unique.md) — Passing this option indicates that duplicate values should be removed from the results.

### Initializers

- [`init(rawValue:)`](ctfontcollectioncopyoptions/init(rawvalue_)~856649.md) — Creates a copy options structure with the specified raw value.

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

### Constants

- [`kCTFontCollectionRemoveDuplicatesOption`](kctfontcollectionremoveduplicatesoption.md)

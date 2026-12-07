---
title: "kCTTypesetterOptionDisableBidiProcessing"
path: /documentation/coretext/kcttypesetteroptiondisablebidiprocessing
url: https://developer.apple.com/documentation/coretext/kcttypesetteroptiondisablebidiprocessing
kind: var
module: Core Text
platforms: "iOS 3.2+ (deprecated 6.0), iPadOS 3.2+ (deprecated 6.0), Mac Catalyst 3.2+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# kCTTypesetterOptionDisableBidiProcessing

*Global Variable*

**Availability:** iOS 3.2+ (deprecated 6.0), iPadOS 3.2+ (deprecated 6.0), Mac Catalyst 3.2+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
let kCTTypesetterOptionDisableBidiProcessing: CFString
```

## Discussion

Disables bidirectional processing. Value must be a CFBoolean object. Default value is `false`. Normally, typesetting applies the Unicode Bidirectional Algorithm as described in Unicode Standard Annex #9. If a typesetter is created with this option set to `true`, no directional reordering is performed, and any directional control characters are ignored.

## See Also

### Constants

- [`kCTTypesetterOptionForcedEmbeddingLevel`](kcttypesetteroptionforcedembeddinglevel.md) — A key that specifies the embedding level of the typesetter’s text.
- [`kCTTypesetterOptionAllowUnboundedLayout`](kcttypesetteroptionallowunboundedlayout.md) — A key that specifies whether the text system lays out text that requires unreasonable effort.

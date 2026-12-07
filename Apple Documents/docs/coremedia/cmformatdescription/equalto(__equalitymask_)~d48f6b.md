---
title: "equalTo(_:equalityMask:)"
path: /documentation/coremedia/cmformatdescription/equalto(_:equalitymask:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/equalto(_:equalitymask:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# equalTo(_:equalityMask:)

*Instance Method*

Evaluates equality for the parts of two audio format descriptions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func equalTo(_ otherFormatDescription: CMAudioFormatDescription, equalityMask: CMFormatDescription.EqualityMask = .all) -> (Bool, equalityMask: CMFormatDescription.EqualityMask)
```

## Parameters

- `otherFormatDescription`: A format description to compare.
- `equalityMask`: A mask that specifies which parts of the descriptions to compare.

## See Also

### Comparing Format Descriptions

- [`==(_:_:)`](==(____)~01cdb1.md) — Equality is derived from
- [`equalTo(_:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)`](equalto(__extensionkeystoignore_sampledescriptionextensionatomkeystoignore_)~e746ba.md) — Evaluates equality for the parts of two audio format descriptions, ignoring the extensions you specify.

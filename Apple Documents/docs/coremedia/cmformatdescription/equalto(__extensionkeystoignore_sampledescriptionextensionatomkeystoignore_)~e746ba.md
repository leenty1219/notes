---
title: "equalTo(_:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)"
path: /documentation/coremedia/cmformatdescription/equalto(_:extensionkeystoignore:sampledescriptionextensionatomkeystoignore:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/equalto(_:extensionkeystoignore:sampledescriptionextensionatomkeystoignore:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# equalTo(_:extensionKeysToIgnore:sampleDescriptionExtensionAtomKeysToIgnore:)

*Instance Method*

Evaluates equality for the parts of two audio format descriptions, ignoring the extensions you specify.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func equalTo(_ otherFormatDescription: CMFormatDescription, extensionKeysToIgnore: [CMFormatDescription.Extensions.Key] = [], sampleDescriptionExtensionAtomKeysToIgnore: [String] = []) -> Bool
```

## Parameters

- `otherFormatDescription`: A format description to compare to.
- `extensionKeysToIgnore`: A list of format description extension keys.
- `sampleDescriptionExtensionAtomKeysToIgnore`: A list of sample description extension atom keys.

## See Also

### Comparing Format Descriptions

- [`==(_:_:)`](==(____)~01cdb1.md) — Equality is derived from
- [`equalTo(_:equalityMask:)`](equalto(__equalitymask_)~d48f6b.md) — Evaluates equality for the parts of two audio format descriptions.

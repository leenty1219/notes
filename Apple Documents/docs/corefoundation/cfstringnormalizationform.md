---
title: "CFStringNormalizationForm"
path: /documentation/corefoundation/cfstringnormalizationform
url: https://developer.apple.com/documentation/corefoundation/cfstringnormalizationform
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringNormalizationForm

*Enumeration*

Unicode normalization forms as described in Unicode Technical Report #15.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFStringNormalizationForm
```

## Topics

### Constants

- [`CFStringNormalizationForm.D`](cfstringnormalizationform/d.md) — Canonical decomposition.
- [`CFStringNormalizationForm.KD`](cfstringnormalizationform/kd.md) — Compatibility decomposition.
- [`CFStringNormalizationForm.C`](cfstringnormalizationform/c.md) — Canonical decomposition followed by canonical composition.
- [`CFStringNormalizationForm.KC`](cfstringnormalizationform/kc.md) — Compatibility decomposition followed by canonical composition.

### Initializers

- [`init(rawValue:)`](cfstringnormalizationform/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Transform Identifiers for CFStringTransform](transform-identifiers-for-cfstringtransform.md) — Constants that identify transforms used with [`CFStringTransform(_:_:_:_:)`](cfstringtransform(________)~669e37.md).

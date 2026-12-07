---
title: "CTCharacterCollection"
path: /documentation/coretext/ctcharactercollection
url: https://developer.apple.com/documentation/coretext/ctcharactercollection
kind: enum
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTCharacterCollection

*Enumeration*

Constants that specify character collections.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CTCharacterCollection
```

## Topics

### Constants

- [`CTCharacterCollection.identityMapping`](ctcharactercollection/identitymapping.md) — The character identifier is equal to the glyph index.
- [`CTCharacterCollection.adobeCNS1`](ctcharactercollection/adobecns1.md) — The Adobe-CNS1 mapping.
- [`CTCharacterCollection.adobeGB1`](ctcharactercollection/adobegb1.md) — The Adobe-GB1 mapping.
- [`CTCharacterCollection.adobeJapan1`](ctcharactercollection/adobejapan1.md) — The Adobe-Japan1 mapping.
- [`CTCharacterCollection.adobeJapan2`](ctcharactercollection/adobejapan2.md) — The Adobe-Japan2 mapping.
- [`CTCharacterCollection.adobeKorea1`](ctcharactercollection/adobekorea1.md) — The Adobe-Korea1 mapping.

### Deprecated

- [`kCTIdentityMappingCharacterCollection`](ctcharactercollection/kctidentitymappingcharactercollection.md) — The character identifier is equal to the glyph index. *(deprecated)*
- [`kCTAdobeCNS1CharacterCollection`](ctcharactercollection/kctadobecns1charactercollection.md) — The Adobe-CNS1 mapping. *(deprecated)*
- [`kCTAdobeGB1CharacterCollection`](ctcharactercollection/kctadobegb1charactercollection.md) — The Adobe-GB1 mapping. *(deprecated)*
- [`kCTAdobeJapan1CharacterCollection`](ctcharactercollection/kctadobejapan1charactercollection.md) — The Adobe-Japan1 mapping. *(deprecated)*
- [`kCTAdobeJapan2CharacterCollection`](ctcharactercollection/kctadobejapan2charactercollection.md) — The Adobe-Japan2 mapping. *(deprecated)*
- [`kCTAdobeKorea1CharacterCollection`](ctcharactercollection/kctadobekorea1charactercollection.md) — The Adobe-Korea1 mapping. *(deprecated)*

### Initializers

- [`init(rawValue:)`](ctcharactercollection/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

---
title: "AVAssetReferenceRestrictions"
path: /documentation/avfoundation/avassetreferencerestrictions
url: https://developer.apple.com/documentation/avfoundation/avassetreferencerestrictions
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAssetReferenceRestrictions

*Structure*

Restrictions to use when resolving references to external media data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVAssetReferenceRestrictions
```

## Topics

### Reference restrictions

- [`forbidAll`](avassetreferencerestrictions/forbidall.md) — The asset can only reference media stored within its container file.
- [`forbidRemoteReferenceToLocal`](avassetreferencerestrictions/forbidremotereferencetolocal.md) — A remote asset shouldn’t follow references to local media.
- [`forbidLocalReferenceToRemote`](avassetreferencerestrictions/forbidlocalreferencetoremote.md) — A local asset shouldn’t follow references to remote media.
- [`forbidCrossSiteReference`](avassetreferencerestrictions/forbidcrosssitereference.md) — A remote asset shouldn’t follow references to remote media data stored at a different host.
- [`forbidLocalReferenceToLocal`](avassetreferencerestrictions/forbidlocalreferencetolocal.md) — A local asset shouldn’t follow references to local media data stored outside its container file.
- [`defaultPolicy`](avassetreferencerestrictions/defaultpolicy.md) — The asset should use the default reference restrictions policy.

### Initializers

- [`init(rawValue:)`](avassetreferencerestrictions/init(rawvalue_)~856649.md) — Creates reference restrictions with an integer value.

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

### Retrieving reference restrictions

- [`referenceRestrictions`](avasset/referencerestrictions.md) — The restrictions that an asset places on how it resolves references to external media.

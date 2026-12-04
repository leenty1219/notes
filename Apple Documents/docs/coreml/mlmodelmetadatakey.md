---
title: "MLModelMetadataKey"
path: /documentation/coreml/mlmodelmetadatakey
url: https://developer.apple.com/documentation/coreml/mlmodelmetadatakey
kind: struct
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLModelMetadataKey

*Structure*

The set of keys the model uses to store values in its metadata dictionary.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct MLModelMetadataKey
```

## Topics

### Metadata keys

- [`author`](mlmodelmetadatakey/author.md) — Key for the author of the model.
- [`description`](mlmodelmetadatakey/description.md) — Key for the overall description of the model.
- [`license`](mlmodelmetadatakey/license.md) — Key for the license of the model.
- [`versionString`](mlmodelmetadatakey/versionstring.md) — Key for the version of the model.
- [`creatorDefinedKey`](mlmodelmetadatakey/creatordefinedkey.md) — Key for the model creator’s custom metadata.

### Creating metadata

- [`init(rawValue:)`](mlmodelmetadatakey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing metadata

- [`classLabels`](mlmodeldescription/classlabels.md) — An array of labels, which can be either strings or a numbers, for classifier models.
- [`metadata`](mlmodeldescription/metadata.md) — A dictionary of the model’s creation information, such as its description, author, version, and license.

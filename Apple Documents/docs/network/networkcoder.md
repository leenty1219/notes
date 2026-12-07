---
title: "NetworkCoder"
path: /documentation/network/networkcoder
url: https://developer.apple.com/documentation/network/networkcoder
kind: protocol
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkCoder

*Protocol*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol NetworkCoder : Sendable
```

## Topics

### Associated Types

- [`Decoder`](networkcoder/decoder.md)
- [`Encoder`](networkcoder/encoder.md)

### Initializers

- [`init()`](networkcoder/init().md)

### Instance Methods

- [`makeDecoder()`](networkcoder/makedecoder().md) — Returns an instance of NetworkDecoder
- [`makeEncoder()`](networkcoder/makeencoder().md) — Returns an instance of NetworkEncoder

### Type Properties

- [`json`](networkcoder/json.md)
- [`propertyList`](networkcoder/propertylist.md)

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`NetworkJSONCoder`](networkjsoncoder.md)
- [`NetworkPropertyListCoder`](networkpropertylistcoder.md)

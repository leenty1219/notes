---
title: "NetworkJSONCoder"
path: /documentation/network/networkjsoncoder
url: https://developer.apple.com/documentation/network/networkjsoncoder
kind: struct
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkJSONCoder

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct NetworkJSONCoder
```

## Topics

### Instance Methods

- [`makeDecoder()`](networkjsoncoder/makedecoder().md) — Make a JSONDecoder that can be used to decode into a Decodable type.
- [`makeEncoder()`](networkjsoncoder/makeencoder().md) — Make a JSONEncoder that can be used to encode an Encodable type.

## Relationships

### Conforms To

- [`NetworkCoder`](networkcoder.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

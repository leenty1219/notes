---
title: "key"
path: /documentation/avfoundation/avmetadataitem/key
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/key
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# key

*Instance Property*

The key of the metadata item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@NSCopying var key: (any NSCopying & NSObjectProtocol)? { get }
```

## Discussion

The key property contains the true key used to identify the contents of the metadata item. This value is specific to the key space of the metadata item.

## See Also

### Accessing keys and key spaces

- [`commonKey`](commonkey.md) — The common key of the metadata item.
- [`keySpace`](keyspace.md) — The key space for the metadata item’s key.

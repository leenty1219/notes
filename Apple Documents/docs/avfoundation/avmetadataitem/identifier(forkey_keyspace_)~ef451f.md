---
title: "identifier(forKey:keySpace:)"
path: /documentation/avfoundation/avmetadataitem/identifier(forkey:keyspace:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/identifier(forkey:keyspace:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# identifier(forKey:keySpace:)

*Type Method*

Returns a metadata identifier for the specified key and key space.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func identifier(forKey key: Any, keySpace: AVMetadataKeySpace) -> AVMetadataIdentifier?
```

## Parameters

- `key`: A key to return an identifier for.
- `keySpace`: A key space to return an identifier for.

## Return Value

A metadata identifier, or `nil` if no equivalent identifier exists.

## See Also

### Translating metadata items

- [`key(forIdentifier:)`](key(foridentifier_)~00cbfb.md) — Returns a metadata key for the specified identifier.
- [`keySpace(forIdentifier:)`](keyspace(foridentifier_)~d3549b.md) — Returns a metadata key space for the specified identifier.

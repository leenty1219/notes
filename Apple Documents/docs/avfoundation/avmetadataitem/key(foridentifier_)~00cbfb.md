---
title: "key(forIdentifier:)"
path: /documentation/avfoundation/avmetadataitem/key(foridentifier:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/key(foridentifier:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# key(forIdentifier:)

*Type Method*

Returns a metadata key for the specified identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func key(forIdentifier identifier: AVMetadataIdentifier) -> Any?
```

## Parameters

- `identifier`: The metadata identifier.

## Return Value

A metadata key.

## See Also

### Translating metadata items

- [`identifier(forKey:keySpace:)`](identifier(forkey_keyspace_)~ef451f.md) — Returns a metadata identifier for the specified key and key space.
- [`keySpace(forIdentifier:)`](keyspace(foridentifier_)~d3549b.md) — Returns a metadata key space for the specified identifier.

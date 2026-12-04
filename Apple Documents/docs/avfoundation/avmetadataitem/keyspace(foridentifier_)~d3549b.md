---
title: "keySpace(forIdentifier:)"
path: /documentation/avfoundation/avmetadataitem/keyspace(foridentifier:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/keyspace(foridentifier:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# keySpace(forIdentifier:)

*Type Method*

Returns a metadata key space for the specified identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func keySpace(forIdentifier identifier: AVMetadataIdentifier) -> AVMetadataKeySpace?
```

## Parameters

- `identifier`: The metadata identifier.

## Return Value

A metadata key space.

## See Also

### Translating metadata items

- [`identifier(forKey:keySpace:)`](identifier(forkey_keyspace_)~ef451f.md) — Returns a metadata identifier for the specified key and key space.
- [`key(forIdentifier:)`](key(foridentifier_)~00cbfb.md) — Returns a metadata key for the specified identifier.

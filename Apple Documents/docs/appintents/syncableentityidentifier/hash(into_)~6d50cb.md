---
title: "hash(into:)"
path: /documentation/appintents/syncableentityidentifier/hash(into:)
url: https://developer.apple.com/documentation/appintents/syncableentityidentifier/hash(into:)
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# hash(into:)

*Instance Method*

Hashes based on the local ID if present, otherwise the stable ID.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func hash(into hasher: inout Hasher)
```

## Discussion

This ensures consistent hashing with equality - identifiers that are equal will produce the same hash value.

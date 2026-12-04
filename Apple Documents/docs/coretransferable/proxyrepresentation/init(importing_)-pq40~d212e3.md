---
title: "init(importing:)"
path: /documentation/coretransferable/proxyrepresentation/init(importing:)-pq40
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(importing:)-pq40
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(importing:)

*Initializer*

Creates a transfer representation that’s imported by proxy through another transfer representation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(importing: @escaping @Sendable (ProxyRepresentation) throws -> Item)
```

## Parameters

- `importing`: A closure that converts the chosen representation into the transported item.

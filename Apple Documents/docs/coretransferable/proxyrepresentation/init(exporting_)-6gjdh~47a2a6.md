---
title: "init(exporting:)"
path: /documentation/coretransferable/proxyrepresentation/init(exporting:)-6gjdh
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(exporting:)-6gjdh
kind: init
module: Core Transferable
platforms: "iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.1+ (deprecated 17.0), visionOS 1.0+, watchOS 9.1+ (deprecated 10.0)"
---

# init(exporting:)

*Initializer*

Creates a transfer representation that’s exported by proxy through another transfer representation.

**Availability:** iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.1+ (deprecated 17.0), visionOS 1.0+, watchOS 9.1+ (deprecated 10.0)

```swift
init(exporting: @escaping @Sendable (Item) async throws -> ProxyRepresentation)
```

## Parameters

- `exporting`: A closure that converts the item into desired representation.

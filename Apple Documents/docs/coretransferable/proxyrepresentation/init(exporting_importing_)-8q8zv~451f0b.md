---
title: "init(exporting:importing:)"
path: /documentation/coretransferable/proxyrepresentation/init(exporting:importing:)-8q8zv
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(exporting:importing:)-8q8zv
kind: init
module: Core Transferable
platforms: "iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.1+ (deprecated 17.0), visionOS 1.0+, watchOS 9.1+ (deprecated 10.0)"
---

# init(exporting:importing:)

*Initializer*

Creates a transfer representation that’s imported and exported by proxy through another transfer representation.

**Availability:** iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.1+ (deprecated 17.0), visionOS 1.0+, watchOS 9.1+ (deprecated 10.0)

```swift
init(exporting: @escaping @Sendable (Item) async throws -> ProxyRepresentation, importing: @escaping @Sendable (ProxyRepresentation) async throws -> Item)
```

## Parameters

- `exporting`: A closure that converts the item into desired representation.
- `importing`: A closure that converts the chosen representation back into the transported item.

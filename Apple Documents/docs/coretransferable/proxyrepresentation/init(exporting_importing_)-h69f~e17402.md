---
title: "init(exporting:importing:)"
path: /documentation/coretransferable/proxyrepresentation/init(exporting:importing:)-h69f
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(exporting:importing:)-h69f
kind: init
module: Core Transferable
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.0+, watchOS 10.2+"
---

# init(exporting:importing:)

*Initializer*

Creates a transfer representation that’s imported and exported by proxy through another transfer representation.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.0+, watchOS 10.2+

```swift
init(exporting: @escaping @Sendable (Item) throws -> ProxyRepresentation, importing: @escaping @Sendable (ProxyRepresentation) async throws -> Item)
```

## Parameters

- `exporting`: A closure that converts the item into desired representation.
- `importing`: A closure that converts the chosen representation back into the transported item.

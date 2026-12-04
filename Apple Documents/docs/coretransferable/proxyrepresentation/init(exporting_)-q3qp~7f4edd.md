---
title: "init(exporting:)"
path: /documentation/coretransferable/proxyrepresentation/init(exporting:)-q3qp
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(exporting:)-q3qp
kind: init
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(exporting:)

*Initializer*

Creates a transfer representation that’s exported by proxy through another transfer representation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(exporting: @escaping @Sendable (Item) throws -> ProxyRepresentation)
```

## Parameters

- `exporting`: A closure that converts the item into desired representation.

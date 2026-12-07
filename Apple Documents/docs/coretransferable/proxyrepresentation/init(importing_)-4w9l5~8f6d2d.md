---
title: "init(importing:)"
path: /documentation/coretransferable/proxyrepresentation/init(importing:)-4w9l5
url: https://developer.apple.com/documentation/coretransferable/proxyrepresentation/init(importing:)-4w9l5
kind: init
module: Core Transferable
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+"
---

# init(importing:)

*Initializer*

Creates a transfer representation that’s imported by proxy through another transfer representation.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 16.1+, visionOS 1.0+, watchOS 9.1+

```swift
init(importing: @escaping @Sendable (ProxyRepresentation) async throws -> Item)
```

## Parameters

- `importing`: A closure that converts the chosen representation into the transported item.

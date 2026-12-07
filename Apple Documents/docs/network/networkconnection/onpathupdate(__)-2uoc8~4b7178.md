---
title: "onPathUpdate(_:)"
path: /documentation/network/networkconnection/onpathupdate(_:)-2uoc8
url: https://developer.apple.com/documentation/network/networkconnection/onpathupdate(_:)-2uoc8
kind: method
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# onPathUpdate(_:)

*Instance Method*

Set a closure to be called when the connection’s path has changed, which may be called multiple times until the connection is cancelled.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@discardableResult final func onPathUpdate(_ handler: @escaping @isolated(any) @Sendable (NetworkConnection<ApplicationProtocol>, NWPath) -> Void) -> Self
```

## Discussion

This closure will inherit the isolation domain of the caller.

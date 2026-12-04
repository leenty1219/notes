---
title: "tryNextEndpoint()"
path: /documentation/network/networkconnection/trynextendpoint()
url: https://developer.apple.com/documentation/network/networkconnection/trynextendpoint()
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# tryNextEndpoint()

*Instance Method*

Cancel the currently connected endpoint, causing the connection to fall through to the next endpoint if available, or to go to the waiting state if no more endpoints are available.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final func tryNextEndpoint()
```

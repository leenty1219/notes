---
title: "init(machServiceName:)"
path: /documentation/foundation/nsxpclistener/init(machservicename:)
url: https://developer.apple.com/documentation/foundation/nsxpclistener/init(machservicename:)
kind: init
module: Foundation
platforms: "macOS 10.8+"
---

# init(machServiceName:)

*Initializer*

Initializes a listener in a LaunchAgent or LaunchDaemon which has a name advertised in a `launchd.plist` file.

**Availability:** macOS 10.8+

```swift
init(machServiceName name: String)
```

## Discussion

For example, you might use this in an agent launched by launchd with a `launchd.plist` contained in `~/Library/LaunchAgents`, or a daemon launched by launchd with a `launchd.plist` contained in `/Library/LaunchDaemons`.

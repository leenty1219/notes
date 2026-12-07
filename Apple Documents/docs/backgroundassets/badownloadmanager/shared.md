---
title: "shared"
path: /documentation/backgroundassets/badownloadmanager/shared
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/shared
kind: property
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# shared

*Type Property*

The download manager that both the app and the extension share.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
class var shared: BADownloadManager { get }
```

## Discussion

Because the download manager is a shared resource, use the `BADownloadManager/withExclusiveControl(_:)` or [`withExclusiveControl(beforeDate:perform:)`](withexclusivecontrol(beforedate_perform_)~bf5f2c.md) methods to acquire exclusive control of the manager before you use it to access, schedule, or cancel downloads.

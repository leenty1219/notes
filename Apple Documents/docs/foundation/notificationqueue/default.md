---
title: "default"
path: /documentation/foundation/notificationqueue/default
url: https://developer.apple.com/documentation/foundation/notificationqueue/default
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# default

*Type Property*

Returns the default notification queue for the current thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var `default`: NotificationQueue { get }
```

## Return Value

Returns the default notification queue for the current thread.

## Discussion

This notification queue uses the default notification center.

---
title: "userActivityWasContinued(_:)"
path: /documentation/foundation/nsuseractivitydelegate/useractivitywascontinued(_:)
url: https://developer.apple.com/documentation/foundation/nsuseractivitydelegate/useractivitywascontinued(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# userActivityWasContinued(_:)

*Instance Method*

Notifies the delegate that the user activity was continued on another device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
optional func userActivityWasContinued(_ userActivity: NSUserActivity)
```

## Parameters

- `userActivity`: The user activity that was continued.

## See Also

### Managing activity continuation

- [`userActivityWillSave(_:)`](useractivitywillsave(__)~547de4.md) — Notifies the delegate that the user activity will be saved to be continued or persisted.

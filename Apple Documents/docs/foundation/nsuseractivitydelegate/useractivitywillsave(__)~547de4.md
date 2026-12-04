---
title: "userActivityWillSave(_:)"
path: /documentation/foundation/nsuseractivitydelegate/useractivitywillsave(_:)
url: https://developer.apple.com/documentation/foundation/nsuseractivitydelegate/useractivitywillsave(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# userActivityWillSave(_:)

*Instance Method*

Notifies the delegate that the user activity will be saved to be continued or persisted.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
optional func userActivityWillSave(_ userActivity: NSUserActivity)
```

## Parameters

- `userActivity`: The user activity to update.

## Discussion

The delegate overrides this method to update the activity with current state.

## See Also

### Managing activity continuation

- [`userActivityWasContinued(_:)`](useractivitywascontinued(__)~7d40aa.md) — Notifies the delegate that the user activity was continued on another device.

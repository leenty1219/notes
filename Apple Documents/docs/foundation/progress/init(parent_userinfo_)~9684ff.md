---
title: "init(parent:userInfo:)"
path: /documentation/foundation/progress/init(parent:userinfo:)
url: https://developer.apple.com/documentation/foundation/progress/init(parent:userinfo:)
kind: init
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(parent:userInfo:)

*Initializer*

Creates a new progress instance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(parent parentProgressOrNil: Progress?, userInfo userInfoOrNil: [ProgressUserInfoKey : Any]? = nil)
```

## Parameters

- `parentProgressOrNil`: The containing [`Progress`](../progress.md) object, if any, to notify when reporting progress, or to consult when checking for cancellation.

  The only valid values are [`current()`](current().md) or `nil`.
- `userInfoOrNil`: The optional user information dictionary for the progress object.

## Discussion

This is the designated initializer for the [`Progress`](../progress.md) class.

## See Also

### Creating Progress Objects

- [`discreteProgress(totalUnitCount:)`](discreteprogress(totalunitcount_)~67e45d.md) — Creates and returns a progress instance with the specified unit count that isn’t part of any existing progress tree.
- [`init(totalUnitCount:)`](init(totalunitcount_)~b844cc.md) — Creates and returns a progress instance.
- [`init(totalUnitCount:parent:pendingUnitCount:)`](init(totalunitcount_parent_pendingunitcount_)~cf5672.md) — Creates a progress instance for the specified progress object with a unit count that’s a portion of the containing object’s total unit count.

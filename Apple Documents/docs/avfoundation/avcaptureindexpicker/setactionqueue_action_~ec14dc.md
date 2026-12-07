---
title: "setActionQueue:action:"
path: /documentation/avfoundation/avcaptureindexpicker/setactionqueue:action:
url: https://developer.apple.com/documentation/avfoundation/avcaptureindexpicker/setactionqueue:action:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# setActionQueue:action:

*Instance Method*

Sets the action to perform on the specified dispatch queue when the control’s value changes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
- (void) setActionQueue:(dispatch_queue_t) actionQueue action:(void (^)(NSInteger selectedIndex)) action;
```

## Parameters

- `actionQueue`: A dispatch queue on which to call the action.
- `action`: The action to perform in response to changes to the control’s value.

## Discussion

If the action modifies a property of the camera system, the specified dispatch queue must represent the camera system’s same exclusive execution context (see [`isSameExclusiveExecutionContext(other:)`](../../swift/serialexecutor/issameexclusiveexecutioncontext(other_)~b76a08.md)).

---
title: "NSRecordAllocationEvent"
path: /documentation/foundation/nsrecordallocationevent
url: https://developer.apple.com/documentation/foundation/nsrecordallocationevent
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRecordAllocationEvent

*Function*

Notes an object or zone allocation event and various other statistics, such as the time and current thread.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
extern void NSRecordAllocationEvent(int eventType, id object);
```

## See Also

### Debugging

- [`NSCountFrames`](nscountframes.md) — Returns the number of call frames on the stack.
- [`NSFrameAddress`](nsframeaddress.md) — Returns the value of the frame pointer of the specified frame.
- [`NSIsFreedObject`](nsisfreedobject.md) — Returns a Boolean indicating whether the specified object has been freed.
- [`NSReturnAddress`](nsreturnaddress.md) — Returns the value of the return address of the specified frame.

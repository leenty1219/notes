---
title: "NSCountFrames"
path: /documentation/foundation/nscountframes
url: https://developer.apple.com/documentation/foundation/nscountframes
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSCountFrames

*Function*

Returns the number of call frames on the stack.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
extern NSUInteger NSCountFrames();
```

## See Also

### Debugging

- [`NSFrameAddress`](nsframeaddress.md) — Returns the value of the frame pointer of the specified frame.
- [`NSIsFreedObject`](nsisfreedobject.md) — Returns a Boolean indicating whether the specified object has been freed.
- [`NSRecordAllocationEvent`](nsrecordallocationevent.md) — Notes an object or zone allocation event and various other statistics, such as the time and current thread.
- [`NSReturnAddress`](nsreturnaddress.md) — Returns the value of the return address of the specified frame.

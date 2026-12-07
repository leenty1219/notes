---
title: "replyWithException:"
path: /documentation/foundation/nsdistantobjectrequest/replywithexception:
url: https://developer.apple.com/documentation/foundation/nsdistantobjectrequest/replywithexception:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# replyWithException:

*Instance Method*

Sends a reply back to the remote object making the distant object request.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (void) replyWithException:(NSException *) exception;
```

## Parameters

- `exception`: The exception to send.

## Discussion

If `exception` is `nil`, the return value of the receiver’s invocation is sent; otherwise, `exception` is sent and is automatically raised when it arrives at its destination.

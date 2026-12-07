---
title: "initWithDelegate:queue:"
path: /documentation/corenfc/nfciso15693readersession/initwithdelegate:queue:
url: https://developer.apple.com/documentation/corenfc/nfciso15693readersession/initwithdelegate:queue:
kind: method
module: Core NFC
platforms: "iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0)"
---

# initWithDelegate:queue:

*Instance Method*

**Availability:** iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0)

```occ
- (instancetype) initWithDelegate:(id<NFCReaderSessionDelegate>) delegate queue:(dispatch_queue_t) queue;
```

## Parameters

- `delegate`: The session will hold a weak ARC reference to this @link NFCReaderSessionDelegate @link/ object.
- `queue`: A dispatch queue where NFCReaderSessionDelegate delegate callbacks will be dispatched to.  A nil value will cause the creation of a serial dispatch queue internally for the session.  The session object will retain the provided dispatch queue.

## Return Value

A new NFCISO15693ReaderSession instance.

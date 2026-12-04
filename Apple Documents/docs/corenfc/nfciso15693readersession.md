---
title: "NFCISO15693ReaderSession"
path: /documentation/corenfc/nfciso15693readersession
url: https://developer.apple.com/documentation/corenfc/nfciso15693readersession
kind: class
module: Core NFC
platforms: "iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0)"
---

# NFCISO15693ReaderSession

*Class*

**Availability:** iOS 11.0+ (deprecated 17.0), iPadOS 11.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0)

```occ
@interface NFCISO15693ReaderSession : NFCReaderSession
```

## Overview

Reader session for processing ISO15693 tags.  @link [NFCReaderSessionDelegate readerSession:didDetectTags:] @link/ will return tag objects that are conformed to the NFCISO15693Tag protocol.  This session requires the “com.apple.developer.nfc.readersession.formats” entitlement in your process.

NOTE: Only one NFCReaderSession can be active at any time in the system. Subsequent opened sessions will get queued up and processed by the system in FIFO order. The NFCISO15693 tag object returned by this session will only respond to the legacy APIs that are introduced in iOS11.

## Topics

### Instance Methods

- [`initWithDelegate:queue:`](nfciso15693readersession/initwithdelegate_queue_~57acea.md) *(deprecated)*
- [`restartPolling`](nfciso15693readersession/restartpolling.md) *(deprecated)*

## Relationships

### Inherits From

- [`NFCReaderSession`](nfcreadersession-swift.class.md) — The abstract base class that represents a reader session for detecting NFC tags.

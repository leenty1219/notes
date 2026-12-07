---
title: "init(pollingOption:delegate:queue:)"
path: /documentation/corenfc/nfctagreadersession/init(pollingoption:delegate:queue:)
url: https://developer.apple.com/documentation/corenfc/nfctagreadersession/init(pollingoption:delegate:queue:)
kind: init
module: Core NFC
platforms: "iOS 13.0+ (deprecated 26.4), iPadOS 13.0+ (deprecated 26.4), Mac Catalyst 13.0+ (deprecated 26.4)"
---

# init(pollingOption:delegate:queue:)

*Initializer*

Creates an NFC tag reader session.

**Availability:** iOS 13.0+ (deprecated 26.4), iPadOS 13.0+ (deprecated 26.4), Mac Catalyst 13.0+ (deprecated 26.4)

```swift
convenience init?(pollingOption: NFCTagReaderSession.PollingOption, delegate: any NFCTagReaderSessionDelegate, queue: DispatchQueue? = nil)
```

## Parameters

- `pollingOption`: One or more options specifying the type of tags that the reader session scans for and detects.
- `delegate`: An object that handles callbacks from the reader session.
- `queue`: A dispatch queue that the reader session uses when making callbacks to the delegate. When queue is `nil`, the session creates and uses a serial dispatch queue.

## See Also

### Creating a Tag Reader Session

- [`NFCTagReaderSession.PollingOption`](pollingoption.md) — Options that determine the type of tags that a reader session should detect during a polling sequence.
- [`NFCTagReaderSessionDelegate`](../nfctagreadersessiondelegate-2joku.md) — A protocol that an object implements to receive callbacks sent from an NFC tag reader session.

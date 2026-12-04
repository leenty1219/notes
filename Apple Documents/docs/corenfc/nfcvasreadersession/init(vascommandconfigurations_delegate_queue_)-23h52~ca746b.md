---
title: "init(vasCommandConfigurations:delegate:queue:)"
path: /documentation/corenfc/nfcvasreadersession/init(vascommandconfigurations:delegate:queue:)-23h52
url: https://developer.apple.com/documentation/corenfc/nfcvasreadersession/init(vascommandconfigurations:delegate:queue:)-23h52
kind: init
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# init(vasCommandConfigurations:delegate:queue:)

*Initializer*

Creates a VAS reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
init(vasCommandConfigurations commandConfigurations: [NFCVASCommandConfiguration], delegate: any NFCVASReaderSessionDelegate, queue: dispatch_queue_t?)
```

## Return Value

A newly initialized VAS reader session object.

## See Also

### Creating a VAS Reader Session

- [`NFCVASCommandConfiguration`](../nfcvascommandconfiguration.md) — An object providing the configuration for a GET VAS DATA command.
- [`NFCVASReaderSessionDelegate`](../nfcvasreadersessiondelegate.md) — A protocol that an object implements to receive callbacks from a VAS reader session.

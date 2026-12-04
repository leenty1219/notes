---
title: "retryInterval"
path: /documentation/corenfc/nfctagcommandconfiguration/retryinterval
url: https://developer.apple.com/documentation/corenfc/nfctagcommandconfiguration/retryinterval
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# retryInterval

*Instance Property*

The time between retries, in seconds.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var retryInterval: TimeInterval { get set }
```

## Discussion

By default, the value of this parameter is `0`.

## See Also

### Configuring a Tag Command

- [`maximumRetries`](maximumretries.md) — The maximum number of retries.

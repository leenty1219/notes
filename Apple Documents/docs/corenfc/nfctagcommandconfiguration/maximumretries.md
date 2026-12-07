---
title: "maximumRetries"
path: /documentation/corenfc/nfctagcommandconfiguration/maximumretries
url: https://developer.apple.com/documentation/corenfc/nfctagcommandconfiguration/maximumretries
kind: property
module: Core NFC
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+"
---

# maximumRetries

*Instance Property*

The maximum number of retries.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+

```swift
var maximumRetries: Int { get set }
```

## Discussion

You can specify up to 256 retries. By default, the value of this parameter is `0`.

## See Also

### Configuring a Tag Command

- [`retryInterval`](retryinterval.md) — The time between retries, in seconds.

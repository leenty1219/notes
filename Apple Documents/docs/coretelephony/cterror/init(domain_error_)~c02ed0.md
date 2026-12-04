---
title: "init(domain:error:)"
path: /documentation/coretelephony/cterror/init(domain:error:)
url: https://developer.apple.com/documentation/coretelephony/cterror/init(domain:error:)
kind: init
module: Core Telephony
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+"
---

# init(domain:error:)

*Initializer*

Creates a Core Telephony error instance with the given values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+

```swift
init(domain: Int32, error: Int32)
```

## Parameters

- `domain`: The domain of the error. See Error Domains for possible values of this parameter.
- `error`: The code of the error.

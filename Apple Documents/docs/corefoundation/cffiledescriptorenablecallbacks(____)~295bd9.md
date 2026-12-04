---
title: "CFFileDescriptorEnableCallBacks(_:_:)"
path: /documentation/corefoundation/cffiledescriptorenablecallbacks(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorenablecallbacks(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorEnableCallBacks(_:_:)

*Function*

Enables callbacks for a given CFFileDescriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorEnableCallBacks(_ f: CFFileDescriptor!, _ callBackTypes: CFOptionFlags)
```

## Parameters

- `f`: A CFFileDescriptor.
- `callBackTypes`: A bitmask that specifies which callbacks to enable (see [Callback Identifiers](1477595-callback-identifiers.md) for possible components).

## See Also

### Managing Callbacks

- [`CFFileDescriptorDisableCallBacks(_:_:)`](cffiledescriptordisablecallbacks(____)~e31195.md) — Disables callbacks for a given CFFileDescriptor.

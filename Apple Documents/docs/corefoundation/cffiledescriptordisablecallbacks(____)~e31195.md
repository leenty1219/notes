---
title: "CFFileDescriptorDisableCallBacks(_:_:)"
path: /documentation/corefoundation/cffiledescriptordisablecallbacks(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptordisablecallbacks(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFFileDescriptorDisableCallBacks(_:_:)

*Function*

Disables callbacks for a given CFFileDescriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFFileDescriptorDisableCallBacks(_ f: CFFileDescriptor!, _ callBackTypes: CFOptionFlags)
```

## Parameters

- `f`: A CFFileDescriptor.
- `callBackTypes`: A bitmask that specifies which callbacks to disable (see [Callback Identifiers](1477595-callback-identifiers.md) for possible components).

## See Also

### Managing Callbacks

- [`CFFileDescriptorEnableCallBacks(_:_:)`](cffiledescriptorenablecallbacks(____)~295bd9.md) — Enables callbacks for a given CFFileDescriptor.

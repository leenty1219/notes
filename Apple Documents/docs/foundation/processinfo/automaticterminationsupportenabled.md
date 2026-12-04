---
title: "automaticTerminationSupportEnabled"
path: /documentation/foundation/processinfo/automaticterminationsupportenabled
url: https://developer.apple.com/documentation/foundation/processinfo/automaticterminationsupportenabled
kind: property
module: Foundation
platforms: "macOS 10.7+"
---

# automaticTerminationSupportEnabled

*Instance Property*

A Boolean value indicating whether the app supports automatic termination.

**Availability:** macOS 10.7+

```swift
var automaticTerminationSupportEnabled: Bool { get set }
```

## Discussion

Without setting this property or setting the equivalent `Info.plist` key (`NSSupportsAutomaticTermination`), the methods [`disableAutomaticTermination(_:)`](disableautomatictermination(__)~fa4fb6.md) and [`enableAutomaticTermination(_:)`](enableautomatictermination(__)~ede352.md) have no effect, although the counter tracking automatic termination opt-outs is still kept up to date to ensure correctness if this is called later. Currently, setting this property to [`false`](../../swift/false.md) has no effect. This property should be set in the app delegate method [`applicationDidFinishLaunching(_:)`](../../appkit/nsapplicationdelegate/applicationdidfinishlaunching(__)~7cc20a.md) or earlier.

## See Also

### Controlling automatic termination

- [`disableAutomaticTermination(_:)`](disableautomatictermination(__)~fa4fb6.md) — Disables automatic termination for the application.
- [`enableAutomaticTermination(_:)`](enableautomatictermination(__)~ede352.md) — Enables automatic termination for the application.

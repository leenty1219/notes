---
title: "kCIUIParameterSet"
path: /documentation/coreimage/kciuiparameterset
url: https://developer.apple.com/documentation/coreimage/kciuiparameterset
kind: var
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# kCIUIParameterSet

*Global Variable*

The set of input parameters to use. The associated value can be [`kCIUISetBasic`](kciuisetbasic.md), [`kCIUISetIntermediate`](kciuisetintermediate.md), [`kCIUISetAdvanced`](kciuisetadvanced.md), or [`kCIUISetDevelopment`](kciuisetdevelopment.md).

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
let kCIUIParameterSet: String
```

## See Also

### Constants

- [`kCIUISetBasic`](kciuisetbasic.md) — Controls that are appropriate for a basic user scenario, that is, the minimum of settings to control the filter.
- [`kCIUISetIntermediate`](kciuisetintermediate.md) — Controls that are appropriate for an intermediate user scenario.
- [`kCIUISetAdvanced`](kciuisetadvanced.md) — Controls that are appropriate for an advanced user scenario.
- [`kCIUISetDevelopment`](kciuisetdevelopment.md) — Controls that should be visible  only for development purposes.

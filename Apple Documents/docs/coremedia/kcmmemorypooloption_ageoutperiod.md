---
title: "kCMMemoryPoolOption_AgeOutPeriod"
path: /documentation/coremedia/kcmmemorypooloption_ageoutperiod
url: https://developer.apple.com/documentation/coremedia/kcmmemorypooloption_ageoutperiod
kind: var
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# kCMMemoryPoolOption_AgeOutPeriod

*Global Variable*

The period of time before the pool recycles its memory.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
let kCMMemoryPoolOption_AgeOutPeriod: CFString
```

## Discussion

Pass a value for this option to the [`CMMemoryPoolCreate(options:)`](cmmemorypoolcreate(options_)~d98c66.md) function.

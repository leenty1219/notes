---
title: "availableNominalSampleRates"
path: /documentation/coreaudio/audiohardwareclock/availablenominalsamplerates
url: https://developer.apple.com/documentation/coreaudio/audiohardwareclock/availablenominalsamplerates
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# availableNominalSampleRates

*Instance Property*

An array of AudioValueRange structs that indicates the valid ranges for the nominal sample rate of the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var availableNominalSampleRates: [AudioValueRange] { get throws }
```

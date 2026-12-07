---
title: "setupPanel(_:determineBestDeviceOfA:orB:)"
path: /documentation/objectivec/nsobject-swift.class/setuppanel(_:determinebestdeviceofa:orb:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setuppanel(_:determinebestdeviceofa:orb:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# setupPanel(_:determineBestDeviceOfA:orB:)

*Instance Method*

Allows the delegate to specify which device is its preferred.

**Availability:** macOS

```swift
func setupPanel(_ aPanel: DRSetupPanel!, determineBestDeviceOfA deviceA: DRDevice!, orB device: DRDevice!) -> DRDevice!
```

## Parameters

- `aPanel`: The panel.
- `deviceA`: A candidate device. May be nil.
- `device`: A candidate device. May be nil.

## Return Value

 One of the two device objects passed in.

## Discussion

When the setup panel is first displayed and again, each time a new device appears, the setup panel will ask the delegate to compare two devices to determine which is most suitable for their content to burn.

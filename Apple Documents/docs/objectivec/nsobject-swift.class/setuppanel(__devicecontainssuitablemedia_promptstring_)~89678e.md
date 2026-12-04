---
title: "setupPanel(_:deviceContainsSuitableMedia:promptString:)"
path: /documentation/objectivec/nsobject-swift.class/setuppanel(_:devicecontainssuitablemedia:promptstring:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setuppanel(_:devicecontainssuitablemedia:promptstring:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# setupPanel(_:deviceContainsSuitableMedia:promptString:)

*Instance Method*

This delegate method allows the delegate to determine if the media inserted in the device is suitable for whatever operation is to be performed.

**Availability:** macOS

```swift
func setupPanel(_ aPanel: DRSetupPanel!, deviceContainsSuitableMedia device: DRDevice!, promptString prompt: AutoreleasingUnsafeMutablePointer<NSString?>!) -> Bool
```

## Parameters

- `aPanel`: The panel.
- `device`: The device that contains the media being asked about.
- `prompt`: 	A pointer to storage for an NSString. Pass back an NSString object describing the media state.

## Return Value

 Return `NO` to disable the default button.

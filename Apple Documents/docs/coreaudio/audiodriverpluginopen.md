---
title: "AudioDriverPlugInOpen"
path: /documentation/coreaudio/audiodriverpluginopen
url: https://developer.apple.com/documentation/coreaudio/audiodriverpluginopen
kind: func
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDriverPlugInOpen

*Function*

**Availability:** Mac Catalyst, macOS

```occ
extern OSStatus AudioDriverPlugInOpen(AudioDriverPlugInHostInfo *inHostInfo);
```

## Parameters

- `inHostInfo`: An AudioDriverPlugInHostInfo struct that tells the plug-in what device it is being instantiated for.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Instantiates a new instance of the driver plug-in.

## See Also

### Functions

- [`AudioConvertHostTimeToNanos(_:)`](audioconverthosttimetonanos(__)~68d6df.md)
- [`AudioConvertNanosToHostTime(_:)`](audioconvertnanostohosttime(__)~0c0408.md)
- [`AudioDeviceCreateIOProcID(_:_:_:_:)`](audiodevicecreateioprocid(________)~0e1f63.md)
- [`AudioDeviceCreateIOProcIDWithBlock(_:_:_:_:)`](audiodevicecreateioprocidwithblock(________)~6d8f7a.md)
- [`AudioDeviceDestroyIOProcID(_:_:)`](audiodevicedestroyioprocid(____)~53ac3e.md)
- [`AudioDeviceGetCurrentTime(_:_:)`](audiodevicegetcurrenttime(____)~1b2f38.md)
- [`AudioDeviceGetNearestStartTime(_:_:_:)`](audiodevicegetneareststarttime(______)~4fde58.md)
- [`AudioDeviceStart(_:_:)`](audiodevicestart(____)~546565.md)
- [`AudioDeviceStartAtTime(_:_:_:_:)`](audiodevicestartattime(________)~de8ed0.md)
- [`AudioDeviceStop(_:_:)`](audiodevicestop(____)~e320a9.md)
- [`AudioDeviceTranslateTime(_:_:_:)`](audiodevicetranslatetime(______)~13f4e6.md)
- [`AudioDriverPlugInClose`](audiodriverpluginclose.md)
- [`AudioDriverPlugInDeviceGetProperty`](audiodriverplugindevicegetproperty.md)
- [`AudioDriverPlugInDeviceGetPropertyInfo`](audiodriverplugindevicegetpropertyinfo.md)
- [`AudioDriverPlugInDeviceSetProperty`](audiodriverplugindevicesetproperty.md)

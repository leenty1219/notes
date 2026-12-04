---
title: "AudioDriverPlugInClose"
path: /documentation/coreaudio/audiodriverpluginclose
url: https://developer.apple.com/documentation/coreaudio/audiodriverpluginclose
kind: func
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDriverPlugInClose

*Function*

**Availability:** Mac Catalyst, macOS

```occ
extern OSStatus AudioDriverPlugInClose(AudioDeviceID inDevice);
```

## Parameters

- `inDevice`: The AudioDeviceID that describes the device whose plug-in instance is being closed.

## Return Value

An OSStatus indicating success or failure.

## Discussion

Closes an instance of the driver plug-in.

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
- [`AudioDriverPlugInDeviceGetProperty`](audiodriverplugindevicegetproperty.md)
- [`AudioDriverPlugInDeviceGetPropertyInfo`](audiodriverplugindevicegetpropertyinfo.md)
- [`AudioDriverPlugInDeviceSetProperty`](audiodriverplugindevicesetproperty.md)
- [`AudioDriverPlugInOpen`](audiodriverpluginopen.md)

---
title: "AudioDriverPlugInStreamGetPropertyInfo"
path: /documentation/coreaudio/audiodriverpluginstreamgetpropertyinfo
url: https://developer.apple.com/documentation/coreaudio/audiodriverpluginstreamgetpropertyinfo
kind: func
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDriverPlugInStreamGetPropertyInfo

*Function*

**Availability:** Mac Catalyst, macOS

```occ
extern OSStatus AudioDriverPlugInStreamGetPropertyInfo(AudioDeviceID inDevice, io_object_t inIOAudioStream, UInt32 inChannel, AudioDevicePropertyID inPropertyID, UInt32 *outSize, Boolean *outWritable);
```

## Parameters

- `inDevice`: The AudioDevice whose stream is being queried.
- `inIOAudioStream`: The IOAudioStream to query.
- `inChannel`: The channel of the property to query where 0 is the main channel.
- `inPropertyID`: The AudioDevicePropertyID of the property to query.
- `outSize`: A pointer to a UInt32 that receives the size of the property data in bytes on exit. This can be NULL if the size information is not being requested.
- `outWritable`: A pointer to a Boolean that receives indication of whether or not the given property can be set. This can be NULL if the writability is not being requested.

## Return Value

An OSStatus indicating success or failure. Note that if the plug-in does not implement the given property, it should return kAudioHardwareUnknownPropertyError to ensure that the HAL handles the property normally.

## Discussion

Retrieve information about the given property of an AudioStream.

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

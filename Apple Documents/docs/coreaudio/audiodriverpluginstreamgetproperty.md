---
title: "AudioDriverPlugInStreamGetProperty"
path: /documentation/coreaudio/audiodriverpluginstreamgetproperty
url: https://developer.apple.com/documentation/coreaudio/audiodriverpluginstreamgetproperty
kind: func
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioDriverPlugInStreamGetProperty

*Function*

**Availability:** Mac Catalyst, macOS

```occ
extern OSStatus AudioDriverPlugInStreamGetProperty(AudioDeviceID inDevice, io_object_t inIOAudioStream, UInt32 inChannel, AudioDevicePropertyID inPropertyID, UInt32 *ioPropertyDataSize, void *outPropertyData);
```

## Parameters

- `inDevice`: The AudioDevice whose stream is being queried.
- `inIOAudioStream`: The IOAudioStream to query.
- `inChannel`: The channel of the property to query where 0 is the main channel.
- `inPropertyID`: The AudioDevicePropertyID of the property to query.
- `ioPropertyDataSize`: A UInt32 which on entry indicates the size of the buffer pointed to by outData and on exit indicates how much of the buffer was used.
- `outPropertyData`: The buffer into which the object will put the data for the given property.

## Return Value

An OSStatus indicating success or failure. Note that if the plug-in does not implement the given property, it should return kAudioHardwareUnknownPropertyError to ensure that the HAL handles the property normally.

## Discussion

Queries an the AudioStream object to get the data of the given property and places it in the provided buffer.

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

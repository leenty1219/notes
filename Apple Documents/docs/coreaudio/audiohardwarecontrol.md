---
title: "AudioHardwareControl"
path: /documentation/coreaudio/audiohardwarecontrol
url: https://developer.apple.com/documentation/coreaudio/audiohardwarecontrol
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareControl

*Class*

Instances of the AudioHardwareControl class encapsulate a single audio control, which provides properties that describe/manipulate a particular aspect of the owning device such as gain, mute, data source selection, etc.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareControl
```

## Topics

### Initializers

- [`init(id:)`](audiohardwarecontrol/init(id_)~9f294d.md)

### Instance Properties

- [`availableItems`](audiohardwarecontrol/availableitems.md) — An array of UInt32s that represent the IDs of all the items available.
- [`booleanValue`](audiohardwarecontrol/booleanvalue.md) — A Bool that represents the value of the boolean control.
- [`element`](audiohardwarecontrol/element.md) — An AudioObjectPropertyElement that indicates which element of the owning device the control applies to.
- [`scope`](audiohardwarecontrol/scope.md) — An AudioObjectPropertyScope that indicates which part of the owning device the control applies to.
- [`selectedItems`](audiohardwarecontrol/selecteditems.md) — An array of UInt32s that are the IDs of the items currently selected.
- [`sliderRange`](audiohardwarecontrol/sliderrange.md) — An array of two UInt32s that represents the inclusive range of values the slider control can take.
- [`sliderValue`](audiohardwarecontrol/slidervalue.md) — A UInt32 that represents the value of the slider control.
- [`stereoPanChannels`](audiohardwarecontrol/stereopanchannels.md) — An array of two UInt32s that indicate which elements of the device the signal is being panned between.
- [`stereoPanValue`](audiohardwarecontrol/stereopanvalue.md) — A Float where 0.0 is full left, 1.0 is full right, and 0.5 is center.
- [`volumeDecibelRange`](audiohardwarecontrol/volumedecibelrange.md) — An AudioValueRange that contains the minimum and maximum dB values the control can have.
- [`volumeDecibelValue`](audiohardwarecontrol/volumedecibelvalue.md) — A Float that represents the value of the volume control in dB.
- [`volumeScalarValue`](audiohardwarecontrol/volumescalarvalue.md) — A Float that represents the value of the volume control. The range is between 0.0 and 1.0 (inclusive).

### Instance Methods

- [`convertToDecibels(fromScalar:)`](audiohardwarecontrol/converttodecibels(fromscalar_)~1a5dd2.md) — Convert a volume scalar value to the equivalent dB value.
- [`convertToScalar(fromDecibels:)`](audiohardwarecontrol/converttoscalar(fromdecibels_)~7ba145.md) — Convert a volume dB value to the equivalent scalar value.
- [`selectorItemKind(fromID:)`](audiohardwarecontrol/selectoritemkind(fromid_)~a02374.md) — This property returns a UInt32 that identifies the kind of selector item the item ID refers to.
- [`selectorItemName(fromID:)`](audiohardwarecontrol/selectoritemname(fromid_)~5b11c1.md) — Translates the given item ID into a human readable name.
- [`setBooleanValue(_:)`](audiohardwarecontrol/setbooleanvalue(__)~e130ab.md) — Set the booleanValue property.
- [`setSelectedItems(_:)`](audiohardwarecontrol/setselecteditems(__)~0738ac.md) — Set the selectedItems property.
- [`setSliderValue(_:)`](audiohardwarecontrol/setslidervalue(__)~a6a5e9.md) — Set the sliderValue property.
- [`setStereoPanValue(_:)`](audiohardwarecontrol/setstereopanvalue(__)~acd584.md) — Set the stereoPanValue property.
- [`setVolumeDecibelValue(_:)`](audiohardwarecontrol/setvolumedecibelvalue(__)~fc6bdc.md) — Set the decibelScalarValue property.
- [`setVolumeScalarValue(_:)`](audiohardwarecontrol/setvolumescalarvalue(__)~8371bb.md) — Set the volumeScalarValue property.

## Relationships

### Inherits From

- [`AudioHardwareObject`](audiohardwareobject.md) — The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set o...

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

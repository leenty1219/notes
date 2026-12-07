---
title: "AudioHardwareObject"
path: /documentation/coreaudio/audiohardwareobject
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject
kind: class
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# AudioHardwareObject

*Class*

The audio HAL provides an abstraction through which applications can access audio hardware. To do this, the HAL provides a small set of audio objects that provide access to the various pieces of the system. Audio objects all have a set of properties that describe and manipulate their state. AudioHardwareObject is a base class for all other audio objects. As such, all classes inherit this set of properties.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
class AudioHardwareObject
```

## Topics

### Initializers

- [`init(id:)`](audiohardwareobject/init(id_)~9f294d.md)

### Instance Properties

- [`baseClassID`](audiohardwareobject/baseclassid.md) — An AudioClassID that identifies the class from which the class of the AudioObject is derived. This value must always be one of the standard classes.
- [`classID`](audiohardwareobject/classid.md) — An AudioClassID that identifies the class of the AudioObject.
- [`creatorBundleID`](audiohardwareobject/creatorbundleid.md) — A String that contains the bundle ID of the plug-in that instantiated the object.
- [`delegates`](audiohardwareobject/delegates.md) — An array of PropertyListenerDelegates used to notify property changes.
- [`firmwareVersion`](audiohardwareobject/firmwareversion.md) — A String that contains the human readable firmware version for the object.
- [`id`](audiohardwareobject/id.md) — A UInt32 that provides a handle on a specific AudioObject.
- [`isIdentifying`](audiohardwareobject/isidentifying.md) — A Bool where a value of true indicates that the object’s hardware is drawing attention to itself, typically by flashing or lighting up its front panel display. A value of false indicates that this function is turned off. This makes it ea...
- [`manufacturer`](audiohardwareobject/manufacturer.md) — A String that contains the human readable name of the manufacturer of the hardware the object is a part of.
- [`modelName`](audiohardwareobject/modelname.md) — A String that contains the human readable model name of the object. The model name differs from name in that two objects of the same model will have the same value for this property but may have different values for name.
- [`name`](audiohardwareobject/name.md) — A String that contains the human readable name of the object.
- [`ownedObjects`](audiohardwareobject/ownedobjects.md) — An array of AudioHardwareObjects that represent all the objects owned by this object.
- [`owner`](audiohardwareobject/owner.md) — An AudioHardwareObject that identifies this object’s owner. Note that all AudioHardwareObject are owned by some other AudioHardwareObject. The only exception is the AudioSystemObject, for which the value of this property is nil.
- [`serialNumber`](audiohardwareobject/serialnumber.md) — A String that contains the human readable serial number for the object.

### Instance Methods

- [`addListener(forProperties:dispatchQueue:)`](audiohardwareobject/addlistener(forproperties_dispatchqueue_)~c5d092.md) — Registers for notifications to be received on the property listener delegates when the given properties change.
- [`hasProperty(address:)`](audiohardwareobject/hasproperty(address_)~7f116e.md) — Queries an AudioHardwareObject about whether or not it has the given property.
- [`isPropertySettable(address:)`](audiohardwareobject/ispropertysettable(address_)~de414a.md) — Queries an AudioHardwareObject about whether or not the given property can be set using setPropertyValue.
- [`propertyData(address:qualifier:)`](audiohardwareobject/propertydata(address_qualifier_)~57a603.md) — Queries an AudioHardwareObject to get the data of the given property.
- [`propertyDataSize(address:qualifier:)`](audiohardwareobject/propertydatasize(address_qualifier_)~56a0d0.md) — Queries an AudioHardwareObject to find the size of the data for the given property.
- [`removeListener(forProperties:dispatchQueue:)`](audiohardwareobject/removelistener(forproperties_dispatchqueue_)~3723eb.md) — Unregisters for receiving notifications when the given properties change.
- [`setCreatorBundleID(_:)`](audiohardwareobject/setcreatorbundleid(__)~819ae4.md) — Set the creatorBundleID property.
- [`setIsIdentifying(_:)`](audiohardwareobject/setisidentifying(__)~6f4628.md) — Set the isIdentifying property.
- [`setName(_:)`](audiohardwareobject/setname(__)~5b2fd6.md) — Set the name property.
- [`setPropertyData(address:qualifier:data:)`](audiohardwareobject/setpropertydata(address_qualifier_data_)-4kzgv~985174.md) — Tells an AudioObject to change the value of the given property using the  provided data.
- [`setPropertyData(address:qualifier:data:)`](audiohardwareobject/setpropertydata(address_qualifier_data_)-7cfn~a942c3.md) — Tells an AudioObject to change the value of the given property using the  provided data.

## Relationships

### Inherited By

- [`AudioHardwareBox`](audiohardwarebox.md) — Instances of the AudioHardwareBox class encapsulate a single audio box, which is a container for other objects (typically device objects). A box publishes identifying information about itself and can be enabled or disabled. A box’s conte...
- [`AudioHardwareClock`](audiohardwareclock.md) — Instances of the AudioHardwareClock class encapsulate individual audio clocks. All audio devices inherit from the audio clock class, which provides several base properties and contains a list of control objects. Clock objects can be used...
- [`AudioHardwareControl`](audiohardwarecontrol.md) — Instances of the AudioHardwareControl class encapsulate a single audio control, which provides properties that describe/manipulate a particular aspect of the owning device such as gain, mute, data source selection, etc.
- [`AudioHardwarePlugin`](audiohardwareplugin.md) — Instances of the AudioHardwarePlugin class encapsulate a single audio HAL plugin, which is a CFBundle loaded by the HAL as a driver to implement device-specific properties and routines.
- [`AudioHardwareProcess`](audiohardwareprocess.md) — Instances of the AudioHardwareProcess class encapsulate a single audio process, which contains information about a client process connected to the HAL.
- [`AudioHardwareStream`](audiohardwarestream.md) — Instances of the AudioHardwareStream class encapsulate a single audio stream, which represents a single buffer of data for transferring across the user/kernel boundary. As such, AudioStreams are the gatekeepers of format information. Eac...
- [`AudioHardwareSystem`](audiohardwaresystem.md) — The audio objects in the HAL are arranged in a containment hierarchy. The root of the hierarchy is the one and only instance of the system class. The properties of the AudioHardwareSystem describe the process global settings such as the ...
- [`AudioHardwareTap`](audiohardwaretap.md) — Instances of the AudioHardwareTap class encapsulate a single audio tap, which can capture outgoing audio from a process or group of processes, and be used as an input stream source in an aggregate device.

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

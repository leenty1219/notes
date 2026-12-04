---
title: "AVMetadataObject"
path: /documentation/avfoundation/avmetadataobject
url: https://developer.apple.com/documentation/avfoundation/avmetadataobject
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+"
---

# AVMetadataObject

*Class*

The abstract superclass for objects provided by a metadata capture output.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.10+, tvOS 9.0+

```swift
class AVMetadataObject
```

## Overview

The `AVMetadataObject` class is an abstract class that defines the basic properties associated with a piece of metadata. These attributes reflect information either about the metadata itself or the media from which the metadata originated. Subclasses are responsible for providing appropriate values for each of the relevant properties.

You shouldn’t subclass `AVMetadataObject` directly. Instead, you use one of the defined subclasses provided by the AVFoundation framework. Similarly, you don’t create instances of this class yourself but use an [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) object to retrieve them from the captured data.

## Topics

### Inspecting the metadata

- [`bounds`](avmetadataobject/bounds.md) — The bounding rectangle associated with the metadata.
- [`duration`](avmetadataobject/duration.md) — The duration of the media associated with this metadata object.
- [`time`](avmetadataobject/time.md) — The media time value associated with the metadata object.
- [`type`](avmetadataobject/type.md) — The type of metadata that this object provides.
- [`AVMetadataObject.ObjectType`](avmetadataobject/objecttype.md) — Constants that identify metadata object types.
- [`isFixedFocus`](avmetadataobject/isfixedfocus.md) — A BOOL indicating whether this metadata object represents a fixed focus.
- [`cinematicVideoFocusMode`](avmetadataobject/cinematicvideofocusmode.md) — The current focus mode when an object is detected during a Cinematic Video recording.
- [`groupID`](avmetadataobject/groupid.md) — An identifier associated with a metadata object used to group it with other metadata objects belonging to a common parent.
- [`objectID`](avmetadataobject/objectid.md) — A unique identifier for each detected object type (face, body, hands, heads, salient objects and focus-tracked objects) in a collection.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMetadataBodyObject`](avmetadatabodyobject.md) — An abstract class that defines the interface for a metadata body object.
- [`AVMetadataCatHeadObject`](avmetadatacatheadobject.md) — A concrete metadata object subclass representing a cat head.
- [`AVMetadataCinematicVideoMetadataObject`](avmetadatacinematicvideometadataobject.md) — A metadata object containing opaque Cinematic video metadata for Cinematic video editing.
- [`AVMetadataDogHeadObject`](avmetadatadogheadobject.md) — A concrete metadata object subclass representing a dog head.
- [`AVMetadataFaceObject`](avmetadatafaceobject.md) — Face information detected by a metadata capture output.
- [`AVMetadataFocusTrackedObject`](avmetadatafocustrackedobject.md) — A metadata object that is maintained in focus by the camera’s auto focus system continuously tracking it.
- [`AVMetadataMachineReadableCodeObject`](avmetadatamachinereadablecodeobject.md) — Barcode information detected by a metadata capture output.
- [`AVMetadataSalientObject`](avmetadatasalientobject.md) — An object representing a single salient area in a picture.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Metadata capture

- [`AVCaptureMetadataInput`](avcapturemetadatainput.md) — A capture input for providing timed metadata to a capture session.
- [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) — A capture output for processing timed metadata produced by a capture session.
- [Metadata types](metadata-types.md) — Inspect the supported metadata object types that the framework supports.

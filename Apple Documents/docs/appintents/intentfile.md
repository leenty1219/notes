---
title: "IntentFile"
path: /documentation/appintents/intentfile
url: https://developer.apple.com/documentation/appintents/intentfile
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentFile

*Structure*

An interface for providing an app entity that represents an on-disk file or file-based resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentFile
```

## Mentioned in

- [Adding parameters to an app intent](adding-parameters-to-an-app-intent.md)
- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Overview

Provide an intent file entity implementation to describe data you store in a file on disk or in memory by providing its associated name and uniform type identifier.

## Topics

### Creating a file

- [`init(data:filename:type:)`](intentfile/init(data_filename_type_)~bded2b.md)
- [`init(fileURL:filename:type:)`](intentfile/init(fileurl_filename_type_)~015e59.md)

### Getting the file information

- [`filename`](intentfile/filename.md) — The human-readable name of the file, which will be displayed to the user.
- [`fileURL`](intentfile/fileurl.md) — URL to the file on disk, if any. If the file isn’t stored on disk, access the contents using the `data` property.
- [`type`](intentfile/type.md) — The uniform type identifier of the file. (i.e. “public.json”, “public.png”, or any custom type) More information about uniform type identifiers can be found in <CoreServices/UTCoreTypes.h>
- [`data`](intentfile/data.md) — The contents of the file. If the file was created with a URL, accessing this property will memory map the file contents.
- [`removedOnCompletion`](intentfile/removedoncompletion.md) — Indicates whether the file should be automatically deleted from disk when the Shortcut is done running. `false` by default.

### Instance Properties

- [`availableContentTypes`](intentfile/availablecontenttypes.md) — Valid content types the `IntentFile` can possibly be converted to.

### Instance Methods

- [`data(contentType:)`](intentfile/data(contenttype_)~124a5c.md) — Requests an `IntentFile` representation as binary data of the requested content type if possible.
- [`file(contentType:destinationDirectory:)`](intentfile/file(contenttype_destinationdirectory_)~9226ec.md) — Requests an `IntentFile` representation as a file url.
- [`withFile(contentType:allowOpenInPlace:fileHandler:)`](intentfile/withfile(contenttype_allowopeninplace_filehandler_)~f669d7.md) — Requests an `IntentFile` representation as a file url.

### Type Aliases

- [`IntentFile.Specification`](intentfile/specification.md)
- [`IntentFile.UnwrappedType`](intentfile/unwrappedtype.md)
- [`IntentFile.ValueType`](intentfile/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](intentfile/defaultresolverspecification.md)

### Enumerations

- [`IntentFile.IntentFileError`](intentfile/intentfileerror.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

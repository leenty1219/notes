---
title: "NSManagedObjectModel"
path: /documentation/coredata/nsmanagedobjectmodel
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectmodel
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSManagedObjectModel

*Class*

A programmatic representation of the `.xcdatamodeld` file describing your objects.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSManagedObjectModel
```

## Mentioned in

- [Setting up a Core Data stack manually](setting-up-a-core-data-stack-manually.md)
- [Setting up a Core Data stack](setting-up-a-core-data-stack.md)

## Overview

The model contains one or more `NSEntityDescription` objects representing the entities in the schema. Each `NSEntityDescription` object has property description objects (instances of subclasses of [`NSPropertyDescription`](nspropertydescription.md)) that represent the properties (or fields) of the entity in the schema. The Core Data framework uses this description in several ways:

- Constraining UI creation in Interface Builder
- Validating attribute and relationship values at runtime
- Mapping between your managed objects and a database or file-based schema for object persistence

A managed object model maintains a mapping between each of its entity objects and a corresponding managed object class for use with the persistent storage mechanisms in the Core Data framework. You can determine the entity for a particular managed object with the `entity` method.

You typically create managed object models using the data modeling tool in Xcode, but it’s possible to build a model programmatically if needed.

### Loading a model file

Managed object model files are typically stored in a project or a framework. To load a model, you provide an URL to the constructor. Note that loading a model doesn’t have the effect of loading all of its entities.

### Storing fetch requests

Frequently, you need a collection of objects that share features in common. Sometimes you can define those features (property values) in advance; sometimes you need to be able to supply values at runtime. For example, suppose you want to retrieve all movies owned by Pixar, or retrieve all movies that earned more than an amount specified by the user at runtime.

Fetch requests are often predefined in a managed object model as templates. They allow you to predefine named queries and their parameters in the model. Typically they contain variables that need to be substituted at runtime. `NSManagedObjectModel` provides an API to retrieve a stored fetch request by name, and to perform variable substitution—see [`fetchRequestTemplate(forName:)`](nsmanagedobjectmodel/fetchrequesttemplate(forname_)~c41d59.md) and [`fetchRequestFromTemplate(withName:substitutionVariables:)`](nsmanagedobjectmodel/fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md).

You typically define fetch request templates using the Data Model editor in Xcode. You can also create fetch request templates programmatically, and associate them with a model using [`setFetchRequestTemplate(_:forName:)`](nsmanagedobjectmodel/setfetchrequesttemplate(__forname_)~a67b70.md).

### Supporting multiple configurations for the same model

You may want to specify different sets of entities for the same model to be used in different situations. For example, suppose certain entities should only be available if a user has administrative privileges. To support this requirement, a model may have more than one configuration. Each configuration is named, and has an associated set of entities. The sets may overlap. You establish configurations programmatically using [`setEntities(_:forConfigurationName:)`](nsmanagedobjectmodel/setentities(__forconfigurationname_)~8ef662.md) or using the Xcode design tool, and retrieve the entities for a given configuration name using [`entities(forConfigurationName:)`](nsmanagedobjectmodel/entities(forconfigurationname_)~aedee4.md).

### Changing models

Because a model describes the structure of the data in a persistent store, changing any parts of a model that alters the schema renders it incompatible with (and so unable to open) the stores it previously created. If you change your schema, you therefore need to migrate the data in existing stores to new version (see [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)). For example, if you add a new entity or a new attribute to an existing entity, you *can’t* open old stores; if you add a validation constraint or set a new default value for an attribute, you *can* open old stores.

### Editing models at runtime

Managed object models are editable until they are used by an object graph manager (a managed object context or a persistent store coordinator). This allows you to create or modify them dynamically until their first use. However, once a model is being used, it *must not* be changed. This is enforced at runtime—when the object manager first fetches data using a model, the whole of that model becomes uneditable. Any attempt to mutate a model or any of its sub-objects after that point throws an exception. If you need to modify a model that’s in use, create a copy, modify the copy, and then discard the objects with the old model.

### Enumerating entities with fast enumeration

In macOS 10.5 and later and on iOS, `NSManagedObjectModel` supports the [`NSFastEnumeration`](../foundation/nsfastenumeration.md) protocol. You can use this to enumerate over a model’s entities, as illustrated in the following example:

```objc
NSManagedObjectModel *aModel = ...;
for (NSEntityDescription *entity in aModel) {
    // entity is each instance of NSEntityDescription in aModel in turn
}
```

## Topics

### Creating a managed object model

- [`init(contentsOf:)`](nsmanagedobjectmodel/init(contentsof_)~d53f41.md) — Initializes the managed object model using the model file at the specified URL.
- [`init()`](nsmanagedobjectmodel/init().md) — Initializes an empty managed object model.
- [`mergedModel(from:)`](nsmanagedobjectmodel/mergedmodel(from_)~1b68bd.md) — Returns a model created by merging all the models found in given bundles.
- [`mergedModel(from:forStoreMetadata:)`](nsmanagedobjectmodel/mergedmodel(from_forstoremetadata_)~dae6ac.md) — Returns a merged model from a specified array for the version information in provided metadata.
- [`init(byMerging:)`](nsmanagedobjectmodel/init(bymerging_)~c6bd73.md) — Creates a single model from an array of existing models.
- [`init(byMerging:forStoreMetadata:)`](nsmanagedobjectmodel/init(bymerging_forstoremetadata_)~7f8a1c.md) — Returns, for the version information in given metadata, a model merged from a given array of models.

### Managing entities and configurations

- [`entities`](nsmanagedobjectmodel/entities.md) — The entities in the model.
- [`entitiesByName`](nsmanagedobjectmodel/entitiesbyname.md) — The entities of the model, keyed by name.
- [`configurations`](nsmanagedobjectmodel/configurations.md) — All the available configuration names of the model.
- [`entities(forConfigurationName:)`](nsmanagedobjectmodel/entities(forconfigurationname_)~aedee4.md) — Returns the entities of the model for a specified configuration.
- [`setEntities(_:forConfigurationName:)`](nsmanagedobjectmodel/setentities(__forconfigurationname_)~8ef662.md) — Associates the specified entities with the model using the given configuration name.

### Manipulating fetch request templates

- [`fetchRequestTemplatesByName`](nsmanagedobjectmodel/fetchrequesttemplatesbyname.md) — A dictionary of the receiver’s fetch request templates, keyed by name.
- [`fetchRequestTemplate(forName:)`](nsmanagedobjectmodel/fetchrequesttemplate(forname_)~c41d59.md) — Returns the fetch request with a specified name.
- [`fetchRequestFromTemplate(withName:substitutionVariables:)`](nsmanagedobjectmodel/fetchrequestfromtemplate(withname_substitutionvariables_)~d7cfa1.md) — Returns a copy of the fetch request template with the variables substituted by values from the substitutions dictionary.
- [`setFetchRequestTemplate(_:forName:)`](nsmanagedobjectmodel/setfetchrequesttemplate(__forname_)~a67b70.md) — Associates the specified fetch request with the receiver using the given name.

### Handling localization

- [`localizationDictionary`](nsmanagedobjectmodel/localizationdictionary.md) — The localization dictionary of the model.

### Versioning and migrating entities

- [`versionChecksum`](nsmanagedobjectmodel/versionchecksum.md) — The Base64-encoded 128-bit model version hash.
- [`versionIdentifiers`](nsmanagedobjectmodel/versionidentifiers.md) — The set of developer-defined version identifiers for the object model.
- [`entityVersionHashesByName`](nsmanagedobjectmodel/entityversionhashesbyname.md) — The dictionary of the model’s entity names and their corresponding version hashes.
- [`isConfiguration(withName:compatibleWithStoreMetadata:)`](nsmanagedobjectmodel/isconfiguration(withname_compatiblewithstoremetadata_)~669a03.md) — Returns a Boolean value that indicates whether a given configuration in the model is compatible with given metadata from a persistent store.

### Working with indexes

- [`NSFetchIndexElementType`](nsfetchindexelementtype.md) — Defines the possible types of index elements.
- [`NSFetchIndexDescription`](nsfetchindexdescription.md) — The description of the index.
- [`NSFetchIndexElementDescription`](nsfetchindexelementdescription.md) — Description of an Index Element

### Initializers

- [`init(byMergingModels:)`](nsmanagedobjectmodel/init(bymergingmodels_)~05b68b.md)
- [`init(byMergingModels:forStoreMetadata:)`](nsmanagedobjectmodel/init(bymergingmodels_forstoremetadata_)~f47821.md)
- [`init(coder:)`](nsmanagedobjectmodel/init(coder_)~4dd5ba.md)
- [`init(contentsOfURL:)`](nsmanagedobjectmodel/init(contentsofurl_)~9663fe.md)

### Type Methods

- [`makeManagedObjectModel(for:mergedWith:)`](nsmanagedobjectmodel/makemanagedobjectmodel(for_mergedwith_)-2tc31~8b22cb.md)
- [`makeManagedObjectModel(for:mergedWith:)`](nsmanagedobjectmodel/makemanagedobjectmodel(for_mergedwith_)-37opo~9a9e4d.md)
- [`makeManagedObjectModel(for:mergedWith:)`](nsmanagedobjectmodel/makemanagedobjectmodel(for_mergedwith_)-7lqq9~98da0a.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSFastEnumeration`](../foundation/nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Object Modeling

- [`NSEntityDescription`](nsentitydescription.md) — A description of a Core Data entity.
- [`NSPropertyDescription`](nspropertydescription.md) — A description of a single property belonging to an entity.
- [`NSAttributeDescription`](nsattributedescription.md) — A description of a single attribute belonging to an entity.
- [`NSDerivedAttributeDescription`](nsderivedattributedescription.md) — A description of an attribute that derives its value by performing a calculation on a related attribute.
- [`NSRelationshipDescription`](nsrelationshipdescription.md) — A description of a relationship between two entities.

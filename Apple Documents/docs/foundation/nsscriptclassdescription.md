---
title: "NSScriptClassDescription"
path: /documentation/foundation/nsscriptclassdescription
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptClassDescription

*Class*

A scriptable class that a macOS app supports.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptClassDescription
```

## Overview

A scriptable application provides scriptability information that describes the commands and objects scripters can use in scripts that target the application. That includes information about the classes those scriptable objects are created from.

An application’s scriptability information is collected automatically by an instance of [`NSScriptSuiteRegistry`](nsscriptsuiteregistry.md). The registry object creates an `NSScriptClassDescription` for each class it finds and caches these objects in memory. Cocoa scripting uses registry information in handling scripting requests that target the application.

A class description instance stores the name, attributes, relationships, and supported commands for a class. For example, a scriptable `document` class for a drawing application might support attributes such as `file` and `file type`, relationships such as collections of `circles`, `rectangles`, and `lines`, and commands such as `align` and `rotate`.

As with many of the classes in Cocoa’s built-in scripting support, your application may never need to directly work with instances of `NSScriptClassDescription`. However, one case where you might need access to a class description is if you override `objectSpecifier` in a scriptable class. For information on how to do this, see [Object Specifiers](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_object_specifiers/SAppsObjectSpecifiers.html#//apple_ref/doc/uid/TP40002164-CH3) in [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164).

Another case where your application may need access to class description information is if you override `indicesOfObjectsByEvaluatingWithContainer:count:` in a specifier class.

Although you can subclass `NSScriptClassDescription`, it is unlikely that you would need to do so, or even to create instances of it.

## Topics

### Initializing a Script Class Description

- [`init(suiteName:className:dictionary:)`](nsscriptclassdescription/init(suitename_classname_dictionary_)~63e5b6.md) — Initializes and returns a newly allocated instance of `NSScriptClassDescription`.

### Getting a Script Class Description

- [`init(for:)`](nsscriptclassdescription/init(for_)~a03a81.md) — Returns the class description for the specified class or, if it is not scriptable, for the first superclass that is.
- [`forKey(_:)`](nsscriptclassdescription/forkey(__)~4e3b75.md) — Returns the class description instance for the class type of the specified attribute or relationship.
- [`superclass`](nsscriptclassdescription/superclass.md) — Returns the class description instance for the superclass of the receiver’s class.

### Getting basic information about the script class

- [`className`](nsscriptclassdescription/classname.md) — Returns the name of the class the receiver describes, as provided at initialization time.
- [`defaultSubcontainerAttributeKey`](nsscriptclassdescription/defaultsubcontainerattributekey.md) — Returns the value of the `DefaultSubcontainerAttribute` entry of the class dictionary from which the receiver was instantiated.
- [`implementationClassName`](nsscriptclassdescription/implementationclassname.md) — Returns the name of the Objective-C class instantiated to implement the scripting class.
- [`isLocationRequiredToCreate(forKey:)`](nsscriptclassdescription/islocationrequiredtocreate(forkey_)~7cc1f6.md) — Returns a Boolean value indicating whether an insertion location must be specified when creating a new object in the specified to-many relationship of the receiver.
- [`suiteName`](nsscriptclassdescription/suitename.md) — Returns the name of the receiver’s suite.

### Getting and comparing Apple event codes

- [`appleEventCode`](nsscriptclassdescription/appleeventcode.md) — Returns the Apple event code associated with the receiver’s class.
- [`appleEventCode(forKey:)`](nsscriptclassdescription/appleeventcode(forkey_)~e6adef.md) — Returns the Apple event code for the specified attribute or relationship in the receiver.
- [`matchesAppleEventCode(_:)`](nsscriptclassdescription/matchesappleeventcode(__)~f4722b.md) — Returns a Boolean value indicating whether a primary or secondary Apple event code in the receiver matches the passed code.

### Getting attribute and relationship information

- [`hasOrderedToManyRelationship(forKey:)`](nsscriptclassdescription/hasorderedtomanyrelationship(forkey_)~955696.md) — Returns a Boolean value indicating whether the described class has an ordered to-many relationship identified by the specified key.
- [`hasProperty(forKey:)`](nsscriptclassdescription/hasproperty(forkey_)~3f726e.md) — Returns a Boolean value indicating whether the described class has a property identified by the specified key.
- [`hasReadableProperty(forKey:)`](nsscriptclassdescription/hasreadableproperty(forkey_)~71cc61.md) — Returns a Boolean value indicating whether the described class has a readable property identified by the specified key.
- [`hasWritableProperty(forKey:)`](nsscriptclassdescription/haswritableproperty(forkey_)~b24114.md) — Returns a Boolean value indicating whether the described class has a writable property identified by the specified key.
- [`key(withAppleEventCode:)`](nsscriptclassdescription/key(withappleeventcode_)~cc2a6b.md) — Given an Apple event code that identifies a property or element class, returns the key for the corresponding attribute, one-to-one relationship, or one-to-many relationship.
- [`type(forKey:)`](nsscriptclassdescription/type(forkey_)~6101bd.md) — Returns the name of the declared type of the attribute or relationship identified by the passed key.

### Getting command information

- [`selector(forCommand:)`](nsscriptclassdescription/selector(forcommand_)~b38d18.md) — Returns the selector associated with the receiver for the specified command description.
- [`supportsCommand(_:)`](nsscriptclassdescription/supportscommand(__)~c5061a.md) — Returns a Boolean value indicating whether the receiver or any superclass supports the specified command.

## Relationships

### Inherits From

- [`NSClassDescription`](nsclassdescription.md) — An abstract class that provides the interface for querying the relationships and properties of a class.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Script Dictionary Description

- [`NSScriptSuiteRegistry`](nsscriptsuiteregistry.md) — The top-level repository of scriptability information for an app at runtime.
- [`NSClassDescription`](nsclassdescription.md) — An abstract class that provides the interface for querying the relationships and properties of a class.
- [`NSScriptCommandDescription`](nsscriptcommanddescription.md) — A script command that a macOS app supports.

---
title: "NSScriptObjectSpecifier"
path: /documentation/foundation/nsscriptobjectspecifier
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptObjectSpecifier

*Class*

An abstract class used to represent natural language expressions.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptObjectSpecifier
```

## Overview

`NSScriptObjectSpecifier` is the abstract superclass for classes that instantiate objects called “object specifiers.” An object specifier represents an AppleScript reference form, which is a natural-language expression such as `words 10 through 20` or `front document` or `words whose color is red`.

The scripting system maps these words or phrases to attributes and relationships of scriptable objects. A reference form rarely occurs in isolation; usually a script statement consists of a series of reference forms preceded by a command and typically connected to each other by `of`, such as:

```objc
get words whose color is blue of paragraph 10 of front document
```

The expression `words whose color is blue of paragraph 10 of front document` specifies a location in the application’s AppleScript object model—the objects the application makes available to scripters. The classes of objects in the object model often closely match the classes of actual objects in the application, but they are not required to. An object specifier locates objects in the running application that correspond to the specified object model objects.

Your application typically creates object specifiers when it implements the `objectSpecifier` method for its scriptable classes. That method is defined by the NSScriptObjectSpecifiers protocol.

It is unlikely that you would ever need to create your own subclass of `NSScriptObjectSpecifier`; the set of valid AppleScript reference forms is determined by Apple Computer and object specifier classes are already implemented for this set. If for some reason you do need to create a subclass, you must override the primitive method [`indicesOfObjectsByEvaluating(withContainer:count:)`](nsscriptobjectspecifier/indicesofobjectsbyevaluating(withcontainer_count_)~67bfdc.md) to return indices to the elements within the container whose values are matched with the child specifier’s key. In addition, you probably need to declare any special instance variables and implement an initializer that invokes super’s designated initializer, [`init(containerClassDescription:containerSpecifier:key:)`](nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md), and initializes these variables.

For a comprehensive treatment of object specifiers, including sample code, see [Object Specifiers](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_object_specifiers/SAppsObjectSpecifiers.html#//apple_ref/doc/uid/TP40002164-CH3) in [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164).

## Topics

### Obtaining an object specifier for a descriptor

- [`init(descriptor:)`](nsscriptobjectspecifier/init(descriptor_)~18223b.md) — Returns a new object specifier for an Apple event descriptor.

### Initializing an object specifier

- [`init(containerClassDescription:containerSpecifier:key:)`](nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) — Returns an `NSScriptObjectSpecifier` object initialized with the given attributes.
- [`init(containerSpecifier:key:)`](nsscriptobjectspecifier/init(containerspecifier_key_)~40d285.md) — Returns an `NSScriptObjectSpecifier` object initialized with a given container specifier  and key.

### Evaluating an object specifier

- [`indicesOfObjectsByEvaluating(withContainer:count:)`](nsscriptobjectspecifier/indicesofobjectsbyevaluating(withcontainer_count_)~67bfdc.md) — This primitive method must be overridden by subclasses to return a pointer to an array of indices identifying objects in the key of a given container that are identified by the receiver of the message.
- [`objectsByEvaluatingSpecifier`](nsscriptobjectspecifier/objectsbyevaluatingspecifier.md) — Returns the actual object represented by the nested series of object specifiers.
- [`objectsByEvaluating(withContainers:)`](nsscriptobjectspecifier/objectsbyevaluating(withcontainers_)~54c254.md) — Returns the actual object or objects specified by the receiver as evaluated in the context of given container object.

### Getting, testing, and setting containers

- [`containerClassDescription`](nsscriptobjectspecifier/containerclassdescription.md) — Sets the class description of the receiver’s container specifier to a given specifier.
- [`containerIsObjectBeingTested`](nsscriptobjectspecifier/containerisobjectbeingtested.md) — Sets whether the receiver’s container should be an object involved in a filter reference or the top-level object.
- [`containerIsRangeContainerObject`](nsscriptobjectspecifier/containerisrangecontainerobject.md) — Sets whether the receiver’s container is to be the container for a range specifier or a top-level object.
- [`container`](nsscriptobjectspecifier/container.md) — Sets the container specifier of the receiver.

### Getting and setting child references

- [`child`](nsscriptobjectspecifier/child.md) — Sets the receiver’s child reference.

### Getting and setting object keys

- [`key`](nsscriptobjectspecifier/key.md) — Sets the key of the receiver.
- [`keyClassDescription`](nsscriptobjectspecifier/keyclassdescription.md) — Returns the class description of the objects specified by the receiver.

### Getting evaluation errors

- [`evaluationError`](nsscriptobjectspecifier/evaluationerror.md) — Returns the object specifier in which an evaluation error occurred.
- [`evaluationErrorNumber`](nsscriptobjectspecifier/evaluationerrornumber.md) — Sets the value of the evaluation error.

### Getting a descriptor for the object specifier

- [`descriptor`](nsscriptobjectspecifier/descriptor.md) — Returns an Apple event descriptor that represents the receiver.

### Constants

- [NSScriptObjectSpecifier—Specifier Evaluation Errors](specifier-evaluation-errors.md) — `NSScriptObjectSpecifier` provides the following constants for error codes for specific problems evaluating specifiers:

### Initializers

- [`init(coder:)`](nsscriptobjectspecifier/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSNameSpecifier`](nsnamespecifier.md) — A specifier for an object in a collection (or container) by name.
- [`NSPropertySpecifier`](nspropertyspecifier.md) — A specifier for a simple attribute value, a one-to-one relationship, or all elements of a to-many relationship.
- [`NSRandomSpecifier`](nsrandomspecifier.md) — A specifier for an arbitrary object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSRangeSpecifier`](nsrangespecifier.md) — A specifier for a range of objects in a container.
- [`NSRelativeSpecifier`](nsrelativespecifier.md) — A specifier that indicates an object in a collection by its position relative to another object.
- [`NSUniqueIDSpecifier`](nsuniqueidspecifier.md) — A specifier for an object in a collection (or container) by unique ID.
- [`NSWhoseSpecifier`](nswhosespecifier.md) — A specifier that indicates every object in a collection matching a condition.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Object Specifiers

- [`NSPropertySpecifier`](nspropertyspecifier.md) — A specifier for a simple attribute value, a one-to-one relationship, or all elements of a to-many relationship.
- [`NSPositionalSpecifier`](nspositionalspecifier.md) — A specifier for an insertion point in a container relative to another object in the container.
- [`NSRandomSpecifier`](nsrandomspecifier.md) — A specifier for an arbitrary object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSRangeSpecifier`](nsrangespecifier.md) — A specifier for a range of objects in a container.
- [`NSUniqueIDSpecifier`](nsuniqueidspecifier.md) — A specifier for an object in a collection (or container) by unique ID.
- [`NSWhoseSpecifier`](nswhosespecifier.md) — A specifier that indicates every object in a collection matching a condition.
- [`NSNameSpecifier`](nsnamespecifier.md) — A specifier for an object in a collection (or container) by name.
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
- [`NSRelativeSpecifier`](nsrelativespecifier.md) — A specifier that indicates an object in a collection by its position relative to another object.

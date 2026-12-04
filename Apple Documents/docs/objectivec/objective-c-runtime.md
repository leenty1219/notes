---
title: "Objective-C Runtime"
path: /documentation/objectivec/objective-c-runtime
url: https://developer.apple.com/documentation/objectivec/objective-c-runtime
kind: collectionGroup
module: Objective-C Runtime
---

# Objective-C Runtime

*API Collection*

Describes the macOS Objective-C runtime library support functions and data structures.

## Overview

The Objective-C runtime is a runtime library that provides support for the dynamic properties of the Objective-C language, and as such is linked to by all Objective-C apps. Objective-C runtime library support functions are implemented in the shared library found at `/usr/lib/libobjc.A.dylib`.

You typically don’t need to use the Objective-C runtime library directly when programming in Objective-C. This API is useful primarily for developing bridge layers between Objective-C and other languages, or for low-level debugging.

The macOS implementation of the Objective-C runtime library is unique to the Mac. For other platforms, the GNU Compiler Collection provides a different implementation with a similar API. This document covers only the macOS implementation.

The low-level Objective-C runtime API is significantly updated in OS X version 10.5. Many functions and all existing data structures are replaced with new functions. The old functions and structures are deprecated in 32-bit and absent in 64-bit mode. The API constrains several values to 32-bit ints even in 64-bit mode—class count, protocol count, methods per class, ivars per class, arguments per method, sizeof(all arguments) per method, and class version number. In addition, the new Objective-C ABI (not described here) further constrains `sizeof(anInstance)` to 32 bits, and three other values to 24 bits—methods per class, ivars per class, and sizeof(a single ivar). Finally, the obsolete `NXHashTable` and `NXMapTable` are limited to 4 billion items.

> **String encoding**
>
>  All `char *` in the runtime API should be considered to have UTF-8 encoding.

“Deprecated” below means “deprecated in OS X version 10.5 for 32-bit code, and disallowed for 64-bit code.”

### Who Should Read This Document

The document is intended for readers who might be interested in learning about the Objective-C runtime.

Because this isn’t a document about C, it assumes some prior acquaintance with that language. However, it doesn’t have to be an extensive acquaintance.

## Topics

### Working with Classes

- [`class_getName(_:)`](class_getname(__)~474a38.md) — Returns the name of a class.
- [`class_getSuperclass(_:)`](class_getsuperclass(__)~4cd12f.md) — Returns the superclass of a class.
- [`class_setSuperclass(_:_:)`](class_setsuperclass(____)~f4e5a6.md) — Sets the superclass of a given class. *(deprecated)*
- [`class_isMetaClass(_:)`](class_ismetaclass(__)~500109.md) — Returns a Boolean value that indicates whether a class object is a metaclass.
- [`class_getInstanceSize(_:)`](class_getinstancesize(__)~bd55f6.md) — Returns the size of instances of a class.
- [`class_getInstanceVariable(_:_:)`](class_getinstancevariable(____)~b691f7.md) — Returns the `Ivar` for a specified instance variable of a given class.
- [`class_getClassVariable(_:_:)`](class_getclassvariable(____)~88d8e0.md) — Returns the `Ivar` for a specified class variable of a given class.
- [`class_addIvar(_:_:_:_:_:)`](class_addivar(__________)~ee9720.md) — Adds a new instance variable to a class.
- [`class_copyIvarList(_:_:)`](class_copyivarlist(____)~f1e17d.md) — Describes the instance variables declared by a class.
- [`class_getIvarLayout(_:)`](class_getivarlayout(__)~210229.md) — Returns a description of the `Ivar` layout for a given class.
- [`class_setIvarLayout(_:_:)`](class_setivarlayout(____)~406437.md) — Sets the `Ivar` layout for a given class.
- [`class_getWeakIvarLayout(_:)`](class_getweakivarlayout(__)~4e9408.md) — Returns a description of the layout of weak `Ivar`s for a given class.
- [`class_setWeakIvarLayout(_:_:)`](class_setweakivarlayout(____)~e32a6f.md) — Sets the layout for weak `Ivar`s for a given class.
- [`class_getProperty(_:_:)`](class_getproperty(____)~269d54.md) — Returns a property with a given name of a given class.
- [`class_copyPropertyList(_:_:)`](class_copypropertylist(____)~940958.md) — Describes the properties declared by a class.
- [`class_addMethod(_:_:_:_:)`](class_addmethod(________)~518cc9.md) — Adds a new method to a class with a given name and implementation.
- [`class_getInstanceMethod(_:_:)`](class_getinstancemethod(____)~0aed98.md) — Returns a specified instance method for a given class.
- [`class_getClassMethod(_:_:)`](class_getclassmethod(____)~bb771c.md) — Returns a pointer to the data structure describing a given class method for a given class.
- [`class_copyMethodList(_:_:)`](class_copymethodlist(____)~52309c.md) — Describes the instance methods implemented by a class.
- [`class_replaceMethod(_:_:_:_:)`](class_replacemethod(________)~fcdca0.md) — Replaces the implementation of a method for a given class.
- [`class_getMethodImplementation(_:_:)`](class_getmethodimplementation(____)~1c03fb.md) — Returns the function pointer that would be called if a particular message were sent to an instance of a class.
- [`class_getMethodImplementation_stret(_:_:)`](class_getmethodimplementation_stret(____)~352a2e.md) — Returns the function pointer that would be called if a particular message were sent to an instance of a class.
- [`class_respondsToSelector(_:_:)`](class_respondstoselector(____)~582365.md) — Returns a Boolean value that indicates whether instances of a class respond to a particular selector.
- [`class_addProtocol(_:_:)`](class_addprotocol(____)~5e63bd.md) — Adds a protocol to a class.
- [`class_addProperty(_:_:_:_:)`](class_addproperty(________)~d1941f.md) — Adds a property to a class.
- [`class_replaceProperty(_:_:_:_:)`](class_replaceproperty(________)~b26d6c.md) — Replace a property of a class.
- [`class_conformsToProtocol(_:_:)`](class_conformstoprotocol(____)~52fb9f.md) — Returns a Boolean value that indicates whether a class conforms to a given protocol.
- [`class_copyProtocolList(_:_:)`](class_copyprotocollist(____)~be6959.md) — Describes the protocols adopted by a class.
- [`class_getVersion(_:)`](class_getversion(__)~8146b9.md) — Returns the version number of a class definition.
- [`class_setVersion(_:_:)`](class_setversion(____)~ca1f35.md) — Sets the version number of a class definition.
- [objc_setFutureClass](1808430-objc_setfutureclass.md) — Used by CoreFoundation’s toll-free bridging.

### Adding Classes

- [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md) — Creates a new class and metaclass.
- [`objc_disposeClassPair(_:)`](objc_disposeclasspair(__)~40c5c0.md) — Destroys a class and its associated metaclass.
- [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md) — Registers a class that was allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).
- [`objc_duplicateClass(_:_:_:)`](objc_duplicateclass(______)~6564b1.md) — Used by Foundation’s Key-Value Observing.

### Instantiating Classes

- [`class_createInstance(_:_:)`](class_createinstance(____)~dd0df4.md) — Creates an instance of a class, allocating memory for the class in the default malloc memory zone.

### Working with Instances

- [`object_getIndexedIvars(_:)`](object_getindexedivars(__)~d44cbf.md) — Returns a pointer to any extra bytes allocated with a instance given object.
- [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) — Reads the value of an instance variable in an object.
- [`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) — Sets the value of an instance variable in an object.
- [`object_getClassName(_:)`](object_getclassname(__)~80f550.md) — Returns the class name of a given object.
- [`object_getClass(_:)`](object_getclass(__)~0ca3e3.md) — Returns the class of an object.
- [`object_setClass(_:_:)`](object_setclass(____)~1215c5.md) — Sets the class of an object.

### Obtaining Class Definitions

- [`objc_getClassList(_:_:)`](objc_getclasslist(____)~a40976.md) — Obtains the list of registered class definitions.
- [`objc_copyClassList(_:)`](objc_copyclasslist(__)~056fc1.md) — Creates and returns a list of pointers to all registered class definitions.
- [`objc_lookUpClass(_:)`](objc_lookupclass(__)~f01432.md) — Returns the class definition of a specified class.
- [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) — Returns the class definition of a specified class.
- [`objc_getRequiredClass(_:)`](objc_getrequiredclass(__)~7e0d98.md) — Returns the class definition of a specified class.
- [`objc_getMetaClass(_:)`](objc_getmetaclass(__)~531529.md) — Returns the metaclass definition of a specified class.

### Working with Instance Variables

- [`ivar_getName(_:)`](ivar_getname(__)~758742.md) — Returns the name of an instance variable.
- [`ivar_getTypeEncoding(_:)`](ivar_gettypeencoding(__)~cf490e.md) — Returns the type string of an instance variable.
- [`ivar_getOffset(_:)`](ivar_getoffset(__)~38931c.md) — Returns the offset of an instance variable.

### Associative References

- [`objc_setAssociatedObject(_:_:_:_:)`](objc_setassociatedobject(________)~d4189b.md) — Sets an associated value for a given object using a given key and association policy.
- [`objc_getAssociatedObject(_:_:)`](objc_getassociatedobject(____)~75f9e1.md) — Returns the value associated with a given object for a given key.
- [`objc_removeAssociatedObjects(_:)`](objc_removeassociatedobjects(__)~0487e3.md) — Removes all associations for a given object.

### Working with Methods

- [`method_getName(_:)`](method_getname(__)~66f368.md) — Returns the name of a method.
- [`method_getImplementation(_:)`](method_getimplementation(__)~b1642e.md) — Returns the implementation of a method.
- [`method_getTypeEncoding(_:)`](method_gettypeencoding(__)~0b92c5.md) — Returns a string describing a method’s parameter and return types.
- [`method_copyReturnType(_:)`](method_copyreturntype(__)~6e3bc7.md) — Returns a string describing a method’s return type.
- [`method_copyArgumentType(_:_:)`](method_copyargumenttype(____)~20942f.md) — Returns a string describing a single parameter type of a method.
- [`method_getReturnType(_:_:_:)`](method_getreturntype(______)~56d9f6.md) — Returns by reference a string describing a method’s return type.
- [`method_getNumberOfArguments(_:)`](method_getnumberofarguments(__)~8a8f10.md) — Returns the number of arguments accepted by a method.
- [`method_getArgumentType(_:_:_:_:)`](method_getargumenttype(________)~c6a73c.md) — Returns by reference a string describing a single parameter type of a method.
- [`method_getDescription(_:)`](method_getdescription(__)~85ac5c.md) — Returns a method description structure for a specified method. *(deprecated)*
- [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) — Sets the implementation of a method.
- [`method_exchangeImplementations(_:_:)`](method_exchangeimplementations(____)~e435df.md) — Exchanges the implementations of two methods.

### Working with Libraries

- [`objc_copyImageNames(_:)`](objc_copyimagenames(__)~87550c.md) — Returns the names of all the loaded Objective-C frameworks and dynamic libraries.
- [`class_getImageName(_:)`](class_getimagename(__)~cdccdd.md) — Returns the name of the dynamic library a class originated from.
- [`objc_copyClassNamesForImage(_:_:)`](objc_copyclassnamesforimage(____)~5113b5.md) — Returns the names of all the classes within a specified library or framework.

### Working with Selectors

- [`sel_getName(_:)`](sel_getname(__)~10c94f.md) — Returns the name of the method specified by a given selector.
- [`sel_registerName(_:)`](sel_registername(__)~e48e13.md) — Registers a method with the Objective-C runtime system, maps the method name to a selector, and returns the selector value.
- [`sel_getUid(_:)`](sel_getuid(__)~ee6629.md) — Registers a method name with the Objective-C runtime system.
- [`sel_isEqual(_:_:)`](sel_isequal(____)~8dfadd.md) — Returns a Boolean value that indicates whether two selectors are equal.

### Working with Protocols

- [`objc_getProtocol(_:)`](objc_getprotocol(__)~fb6352.md) — Returns a specified protocol.
- [`objc_copyProtocolList(_:)`](objc_copyprotocollist(__)~321771.md) — Returns an array of all the protocols known to the runtime.
- [`objc_allocateProtocol(_:)`](objc_allocateprotocol(__)~4dd1c0.md) — Creates a new protocol instance.
- [`objc_registerProtocol(_:)`](objc_registerprotocol(__)~9ce30d.md) — Registers a newly created protocol with the Objective-C runtime.
- [`protocol_addMethodDescription(_:_:_:_:_:)`](protocol_addmethoddescription(__________)~4d855b.md) — Adds a method to a protocol.
- [`protocol_addProtocol(_:_:)`](protocol_addprotocol(____)~173ffa.md) — Adds a registered protocol to another protocol that is under construction.
- [`protocol_addProperty(_:_:_:_:_:_:)`](protocol_addproperty(____________)~b0569e.md) — Adds a property to a protocol that is under construction.
- [`protocol_getName(_:)`](protocol_getname(__)~c1ae4d.md) — Returns the name of a protocol.
- [`protocol_isEqual(_:_:)`](protocol_isequal(____)~7f59e5.md) — Returns a Boolean value that indicates whether two protocols are equal.
- [`protocol_copyMethodDescriptionList(_:_:_:_:)`](protocol_copymethoddescriptionlist(________)~1aa713.md) — Returns an array of method descriptions of methods meeting a given specification for a given protocol.
- [`protocol_getMethodDescription(_:_:_:_:)`](protocol_getmethoddescription(________)~dacce1.md) — Returns a method description structure for a specified method of a given protocol.
- [`protocol_copyPropertyList(_:_:)`](protocol_copypropertylist(____)~76da71.md) — Returns an array of the properties declared by a protocol.
- [`protocol_getProperty(_:_:_:_:)`](protocol_getproperty(________)~20f353.md) — Returns the specified property of a given protocol.
- [`protocol_copyProtocolList(_:_:)`](protocol_copyprotocollist(____)~d289da.md) — Returns an array of the protocols adopted by a protocol.
- [`protocol_conformsToProtocol(_:_:)`](protocol_conformstoprotocol(____)~80be34.md) — Returns a Boolean value that indicates whether one protocol conforms to another protocol.

### Working with Properties

- [`property_getName(_:)`](property_getname(__)~e78bf0.md) — Returns the name of a property.
- [`property_getAttributes(_:)`](property_getattributes(__)~d60449.md) — Returns the attribute string of a property.
- [`property_copyAttributeValue(_:_:)`](property_copyattributevalue(____)~3ce08a.md) — Returns the value of a property attribute given the attribute name.
- [`property_copyAttributeList(_:_:)`](property_copyattributelist(____)~6c1557.md) — Returns an array of property attributes for a given property.

### Using Objective-C Language Features

- [`objc_enumerationMutation(_:)`](objc_enumerationmutation(__)~569d3a.md) — Inserted by the compiler when a mutation is detected during a foreach iteration.
- [`objc_setEnumerationMutationHandler(_:)`](objc_setenumerationmutationhandler(__)~cd6f01.md) — Sets the current mutation handler.
- [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md) — Creates a pointer to a function that calls the specified block when the method is called.
- [`imp_getBlock(_:)`](imp_getblock(__)~73526b.md) — Returns the block associated with an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md).
- [`imp_removeBlock(_:)`](imp_removeblock(__)~a24148.md) — Disassociates a block from an `IMP` that was created using [`imp_implementationWithBlock(_:)`](imp_implementationwithblock(__)~662c36.md), and releases the copy of the block that was created.
- [`objc_loadWeak(_:)`](objc_loadweak(__)~0b12cb.md) — Loads the object referenced by a weak pointer and returns it.
- [`objc_storeWeak(_:_:)`](objc_storeweak(____)~489d2e.md) — Stores a new value in a `__weak` variable.

### Class-Definition Data Structures

- [`Method`](method.md) — An opaque type that represents a method in a class definition.
- [`Ivar`](ivar.md) — An opaque type that represents an instance variable.
- [`Category`](category.md) — An opaque type that represents a category.
- [`objc_property_t`](objc_property_t.md) — An opaque type that represents an Objective-C declared property.
- [`IMP`](imp.md) — A pointer to the start of a method implementation.
- [`objc_method_description`](objc_method_description.md) — Defines an Objective-C method.
- [objc_cache](objc_cache.md) — Performance optimization for method calls. Contains pointers to recently used methods.
- [`objc_property_attribute_t`](objc_property_attribute_t.md) — Defines a property attribute.

### Instance Data Types

- [`objc_object`](objc_object.md) — Represents an instance of a class.
- [`objc_super`](objc_super-swift.struct.md) — Specifies the superclass of an instance.

### Associative References

- [`objc_AssociationPolicy`](objc_associationpolicy.md) — Type to specify the behavior of an association.

## See Also

### Related Documentation

- [Objective-C Runtime Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40008048)

### Reference

- [Objective-C Structures](objective-c-structures.md)
- [Objective-C Constants](objective-c-constants.md)
- [Objective-C Functions](objective-c-functions.md)
- [Objective-C Data Types](objective-c-data-types.md)
- [Objective-C Macros](objective-c-macros.md)
- [Objective-C Enumerations](objective-c-enums.md)

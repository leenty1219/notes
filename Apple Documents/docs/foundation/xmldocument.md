---
title: "XMLDocument"
path: /documentation/foundation/xmldocument
url: https://developer.apple.com/documentation/foundation/xmldocument
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLDocument

*Class*

An XML document as internalized into a logical tree structure.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class XMLDocument
```

## Mentioned in

- [setURI:](nsxmlnode-seturi.md)

## Overview

An [`XMLDocument`](xmldocument.md) object can have multiple child nodes but only one element, the root element. Any other node must be a [`XMLNode`](xmlnode.md) object representing a comment or a processing instruction. If you attempt to add any other kind of child node to an [`XMLDocument`](xmldocument.md) object, such as an attribute, namespace, another document object, or an element other than the root, [`XMLDocument`](xmldocument.md) raises an exception. If you add a valid child node and that object already has a parent, [`XMLDocument`](xmldocument.md) raises an exception. An [`XMLDocument`](xmldocument.md) object may also have document-global attributes, such as XML version, character encoding, referenced DTD, and MIME type.

The initializers of the [`XMLDocument`](xmldocument.md) class read an external source of XML, whether it be a local file or remote website, parse it, and process it into the tree representation. You can also construct an [`XMLDocument`](xmldocument.md) programmatically. There are accessor methods for getting and setting document attributes, methods for transforming documents using XSLT, a method for dynamically validating a document, and methods for printing out the content of an [`XMLDocument`](xmldocument.md) as XML, XHTML, HTML, or plain text.

The [`XMLDocument`](xmldocument.md) class is thread-safe as long as any given instance is used only in one thread.

### Subclassing Notes

#### Methods to Override

To subclass `NSXMLDocument` you need to override the primary initializer, [`init(data:options:)`](xmldocument/init(data_options_)~d4c873.md), and the methods listed below. In most cases, you need only invoke the superclass implementation, adding any subclass-specific code before or after the invocation, as necessary.

- [`rootElement()`](xmldocument/rootelement().md)
- [`setChildren(_:)`](xmldocument/setchildren(__)~5367ad.md)
- [`removeChild(at:)`](xmldocument/removechild(at_)~cebde7.md)
- [`insertChild(_:at:)`](xmldocument/insertchild(__at_)~cedfe1.md)
- [`characterEncoding`](xmldocument/characterencoding.md)
- [`characterEncoding`](xmldocument/characterencoding.md)
- [`documentContentKind`](xmldocument/documentcontentkind.md)
- [`documentContentKind`](xmldocument/documentcontentkind.md)
- [`dtd`](xmldocument/dtd.md)
- [`mimeType`](xmldocument/mimetype.md)
- [`isStandalone`](xmldocument/isstandalone.md)
- [`version`](xmldocument/version.md)
- [`version`](xmldocument/version.md)

By default `NSXMLDocument` implements the `NSObject` [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) method to perform a deep comparison: two `NSXMLDocument` objects are not considered equal unless they have the same name, same child nodes, same attributes, and so on. The comparison does not consider the parent node (and hence the node’s location). If you want a different standard of comparison, override `isEqual:`.

#### Special Considerations

Because of the architecture and data model of NSXML, when it parses and processes a source of XML it cannot know about your subclass unless you override the class method [`replacementClass(for:)`](xmldocument/replacementclass(for_)~00c157.md) to return your custom class in place of an `NSXML` class. If your custom class has no direct `NSXML` counterpart—for example, it is a subclass of `NSXMLNode` that represents CDATA sections—then you can walk the tree after it has been created and insert the new node where appropriate.

## Topics

### Initializing NSXMLDocument Objects

- [`init(contentsOf:options:)`](xmldocument/init(contentsof_options_)~d45eaa.md) — Initializes and returns an NSXMLDocument object created from the XML or HTML contents of a URL-referenced source
- [`init(data:options:)`](xmldocument/init(data_options_)~d4c873.md) — Initializes and returns an `NSXMLDocument` object created from an [`NSData`](nsdata.md) object.
- [`init(rootElement:)`](xmldocument/init(rootelement_)~89faa6.md) — Returns an `NSXMLDocument` object initialized with a single child, the root element.
- [`init(xmlString:options:)`](xmldocument/init(xmlstring_options_)-65m2r~506a96.md) — Initializes and returns an `NSXMLDocument` object created from a string containing XML markup text.
- [`replacementClass(for:)`](xmldocument/replacementclass(for_)~00c157.md) — Overridden by subclasses to substitute a custom class for an NSXML class that the parser uses to create node instances.

### Managing Document Attributes

- [`characterEncoding`](xmldocument/characterencoding.md) — Sets the character encoding of the receiver to `encoding`,
- [`documentContentKind`](xmldocument/documentcontentkind.md) — Sets the kind of output content for the receiver.
- [`dtd`](xmldocument/dtd.md) — Returns an [`XMLDTD`](xmldtd.md) object representing the internal DTD associated with the receiver.
- [`isStandalone`](xmldocument/isstandalone.md) — Sets a Boolean value that specifies whether the receiver represents a standalone XML document.
- [`mimeType`](xmldocument/mimetype.md) — Returns the MIME type for the receiver.
- [`version`](xmldocument/version.md) — Sets the version of the receiver’s XML.

### Setting Document URI

- [setURI:](nsxmlnode-seturi.md) — Sets the URI of the receiver.

### Managing the Root Element

- [`rootElement()`](xmldocument/rootelement().md) — Returns the root element of the receiver.
- [`setRootElement(_:)`](xmldocument/setrootelement(__)~9a1845.md) — Set the root element of the receiver.

### Adding and Removing Child Nodes

- [`addChild(_:)`](xmldocument/addchild(__)~e151b5.md) — Adds a child node after the last of the receiver’s existing children.
- [`insertChild(_:at:)`](xmldocument/insertchild(__at_)~cedfe1.md) — Inserts a node object at specified position in the receiver’s array of children.
- [`insertChildren(_:at:)`](xmldocument/insertchildren(__at_)~ae41d1.md) — Inserts an array of children at a specified position in the receiver’s array of children.
- [`removeChild(at:)`](xmldocument/removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`replaceChild(at:with:)`](xmldocument/replacechild(at_with_)~c2361d.md) — Replaces the child node of the receiver located at a specified position in its array of children with another node.
- [`setChildren(_:)`](xmldocument/setchildren(__)~5367ad.md) — Sets the child nodes of the receiver.

### Transforming a Document Using XSLT

- [`object(byApplyingXSLT:arguments:)`](xmldocument/object(byapplyingxslt_arguments_)~2bfce3.md) — Applies the XSLT pattern rules and templates (specified as a data object) to the receiver and returns a document object containing transformed XML or HTML markup.
- [`object(byApplyingXSLTString:arguments:)`](xmldocument/object(byapplyingxsltstring_arguments_)~46c392.md) — Applies the XSLT pattern rules and templates (specified as a string) to the receiver and returns a document object containing transformed XML or HTML markup.
- [`objectByApplyingXSLT(at:arguments:)`](xmldocument/objectbyapplyingxslt(at_arguments_)~448806.md) — Applies the XSLT pattern rules and templates located at a specified URL to the receiver and returns a document object containing transformed XML markup or an [`NSData`](nsdata.md) object containing plain text, RTF text, and so on.

### Writing a Document as XML Data

- [`xmlData`](xmldocument/xmldata.md) — Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.
- [`xmlData(options:)`](xmldocument/xmldata(options_)~8f0d47.md) — Returns the XML string representation of the receiver—that is, the entire document—encapsulated in a data object.

### Validating a Document

- [`validate()`](xmldocument/validate().md) — Validates the document against the governing schema and returns whether the document conforms to the schema.

### Constants

- [Input and Output Options](input_and_output_options.md) — Input and output options specifically intended for `NSXMLDocument` objects.
- [`XMLDocument.ContentKind`](xmldocument/contentkind.md) — Type used to define the kind of document content.
- [Document Content Types](document-content-types.md) — Define document types.

### Initializers

- [`init()`](xmldocument/init().md)
- [`init(XMLString:options:)`](xmldocument/init(xmlstring_options_)-87dms~5a4c28.md)
- [`init(contentsOfURL:options:)`](xmldocument/init(contentsofurl_options_)~a086c1.md)

## Relationships

### Inherits From

- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tree-Based Processing

- [`XMLDTD`](xmldtd.md) — A representation of a Document Type Definition.
- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.
- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.

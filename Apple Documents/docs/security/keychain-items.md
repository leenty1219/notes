---
title: "Keychain items"
path: /documentation/security/keychain-items
url: https://developer.apple.com/documentation/security/keychain-items
kind: collectionGroup
module: Security
---

# Keychain items

*API Collection*

Embed confidential information in items that you store in a keychain.

## Overview

When you want to store a secret such as a password or cryptographic key, you package it as a keychain item. Along with the data itself, you provide a set of publicly visible attributes both to control the item’s accessibility and to make it searchable. As shown in Figure 1, keychain services handles data encryption and storage (including data attributes) in a keychain, which is an encrypted database stored on disk. Later, authorized processes use keychain services to find the item and decrypt its data.

![Diagram showing data being encrypted and then combined with attributes into a keychain item before being stored in a keychain.](https://developer.apple.com/images/com.apple.security/media-2891903@2x.png)

## Topics

### Essentials

- [Using the keychain to manage user secrets](using-the-keychain-to-manage-user-secrets.md) — Relieve the user of remembering small secrets by storing them in the keychain.
- [TN3137: On Mac keychain APIs and implementations](../technotes/tn3137-on-mac-keychains.md) — Learn how the keychain on macOS differs from other Apple platforms.
- [`SecKeychainItem`](seckeychainitem.md) — An opaque type that represents a keychain item.
- [`SecKeychainItemGetTypeID()`](seckeychainitemgettypeid().md) — Returns the unique identifier of the opaque type to which a keychain item object belongs. *(deprecated)*

### Adding keychain items

- [Adding a password to the keychain](adding-a-password-to-the-keychain.md) — Add network credentials to the keychain on behalf of the user.
- [`SecItemAdd(_:_:)`](secitemadd(____)~721a68.md) — Adds one or more items to a keychain.
- [Item class keys and values](item-class-keys-and-values.md) — Specify the class of a keychain item.
- [Item attribute keys and values](item-attribute-keys-and-values.md) — Specify the attributes of keychain items.

### Keychain item search

- [Searching for keychain items](searching-for-keychain-items.md) — Find keychain items based on search criteria that you specify.
- [`SecItemCopyMatching(_:_:)`](secitemcopymatching(____)~7979b8.md) — Returns one or more keychain items that match a search query, or copies attributes of specific keychain items.
- [Search attribute keys and values](search-attribute-keys-and-values.md) — Filter a keychain item search.
- [Item return result keys](item-return-result-keys.md) — Specify how you want returned keychain item data formatted.

### Keychain item modification

- [Updating and deleting keychain items](updating-and-deleting-keychain-items.md) — Modify items in the keychain when the user’s data changes.
- [`SecItemUpdate(_:_:)`](secitemupdate(____)~31d8b0.md) — Modifies items that match a search query.
- [`SecItemDelete(_:)`](secitemdelete(__)~05ebf8.md) — Deletes items that match a search query.

### Keychain item access

- [Sharing access to keychain items among a collection of apps](sharing-access-to-keychain-items-among-a-collection-of-apps.md) — Enable apps to share keychain items with each other by adding the apps to an access group.
- [`Keychain Access Groups Entitlement`](../bundleresources/entitlements/keychain-access-groups.md) — The identifiers for the keychain groups that the app may share items with.
- [Restricting keychain item accessibility](restricting-keychain-item-accessibility.md) — Set the conditions under which an app can access a keychain item such as a password.
- [`SecAccessControlCreateWithFlags(_:_:_:_:)`](secaccesscontrolcreatewithflags(________)~abe9c5.md) — Creates a new access control object with the specified protection type and flags.
- [`SecAccessControlCreateFlags`](secaccesscontrolcreateflags.md) — Access control constants that dictate how a keychain item may be used.
- [`SecAccessControl`](secaccesscontrol.md) — An opaque type that contains information about how a keychain item may be used.
- [`SecAccessControlGetTypeID()`](secaccesscontrolgettypeid().md) — Returns the unique identifier of the opaque type to which a keychain item access control object belongs.

### Import and export

- [`SecItemImport(_:_:_:_:_:_:_:_:)`](secitemimport(________________)~cc4afb.md) — Imports one or more certificates, keys, or identities and optionally adds them to a keychain.
- [`SecItemExport(_:_:_:_:_:)`](secitemexport(__________)~f94273.md) — Exports one or more certificates, keys, or identities.
- [`SecExternalFormat`](secexternalformat.md) — The external format of a keychain item.
- [`SecExternalItemType`](secexternalitemtype.md) — The import item type.
- [`SecItemImportExportFlags`](secitemimportexportflags.md) — The import and export function flags.
- [`SecItemImportExportKeyParameters`](secitemimportexportkeyparameters.md) — The import/export parameter structure.
- [`SecKeyImportExportFlags`](seckeyimportexportflags.md) — The import/export parameter structure flags.
- [`SEC_KEY_IMPORT_EXPORT_PARAMS_VERSION`](sec_key_import_export_params_version.md) — The import/export parameter structure version.
- [`SecKeyImportExportParameters`](seckeyimportexportparameters.md) — The legacy import/export parameter structure. *(deprecated)*

### Legacy keychain item creation

- [`SecKeychainItemCreateFromContent(_:_:_:_:_:_:_:)`](seckeychainitemcreatefromcontent(______________)~32114a.md) — Creates a new keychain item from the supplied parameters. *(deprecated)*
- [`SecKeychainItemCreateCopy(_:_:_:_:)`](seckeychainitemcreatecopy(________)~58788a.md) — Copies a keychain item from one keychain to another. *(deprecated)*
- [`SecKeychainItemCreatePersistentReference(_:_:)`](seckeychainitemcreatepersistentreference(____)~fbd013.md) — Creates a persistent reference for a keychain item. *(deprecated)*
- [`SecKeychainItemCopyFromPersistentReference(_:_:)`](seckeychainitemcopyfrompersistentreference(____)~278ceb.md) — Provides a keychain item reference, given a persistent reference. *(deprecated)*
- [`SecItemClass`](secitemclass.md) — Specifies a keychain item’s class code.

### Legacy keychain item management

- [`SecKeychainItemCopyAttributesAndData(_:_:_:_:_:_:)`](seckeychainitemcopyattributesanddata(____________)~3edc68.md) — Retrieves the data and/or attributes stored in the given keychain item. *(deprecated)*
- [`SecKeychainItemModifyAttributesAndData(_:_:_:_:)`](seckeychainitemmodifyattributesanddata(________)~aefbd8.md) — Updates an existing keychain item after changing its attributes or data. *(deprecated)*
- [`SecKeychainItemFreeAttributesAndData(_:_:)`](seckeychainitemfreeattributesanddata(____)~31ba56.md) — Releases the memory used by the keychain attribute list and/or the keychain data retrieved in a call to `SecKeychainItemCopyAttributesAndData`. *(deprecated)*
- [`SecKeychainItemCopyContent(_:_:_:_:_:)`](seckeychainitemcopycontent(__________)~b6886a.md) — Copies the data and attributes stored in the given keychain item. *(deprecated)*
- [`SecKeychainItemModifyContent(_:_:_:_:)`](seckeychainitemmodifycontent(________)~6c18c5.md) — Updates an existing keychain item after changing its attributes and/or data. *(deprecated)*
- [`SecKeychainItemFreeContent(_:_:)`](seckeychainitemfreecontent(____)~26230c.md) — Releases the memory used by the keychain attribute list and the keychain data retrieved in a call to the [`SecKeychainItemCopyContent(_:_:_:_:_:)`](seckeychainitemcopycontent(__________)~b6886a.md) function. *(deprecated)*
- [`SecKeychainItemCopyKeychain(_:_:)`](seckeychainitemcopykeychain(____)~6a3455.md) — Returns the keychain object of a given keychain item. *(deprecated)*
- [`SecKeychainItemDelete(_:)`](seckeychainitemdelete(__)~5eed44.md) — Deletes a keychain item from the default keychain’s permanent data store. *(deprecated)*
- [`SecKeychainAttrType`](seckeychainattrtype.md) — The keychain attribute type.
- [`SecKeychainAttribute`](seckeychainattribute.md) — A structure that holds a single keychain attribute.
- [`SecKeychainAttributePtr`](seckeychainattributeptr.md) — A pointer to a keychain attribute structure.
- [`SecKeychainAttributeList`](seckeychainattributelist.md) — A list of keychain attributes.

### Legacy attribute info

- [`SecKeychainAttributeInfoForItemID(_:_:_:)`](seckeychainattributeinfoforitemid(______)~1b1a0f.md) — Obtains tags for all possible attributes of a given item class. *(deprecated)*
- [`SecKeychainFreeAttributeInfo(_:)`](seckeychainfreeattributeinfo(__)~f6acc5.md) — Releases the memory acquired by calling the `SecKeychainAttributeInfoForItemID` function. *(deprecated)*
- [`SecKeychainAttributeInfo`](seckeychainattributeinfo.md) — A structure that represents an attribute.
- [`SecItemAttr`](secitemattr.md) — Specifies a keychain item’s attributes.
- [Keychain Item Attribute Constants For Keys](keychain-item-attribute-constants-for-keys.md) — Specifies the attributes for a key item in a keychain.
- [`SecAFPServerSignature`](secafpserversignature.md) — Represents a 16-byte Apple File Protocol server signature block. *(deprecated)*

### Legacy password storage

- [`SecKeychainAddInternetPassword(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](seckeychainaddinternetpassword(______________________________)~6308c0.md) — Adds a new Internet password to a keychain. *(deprecated)*
- [`SecKeychainFindInternetPassword(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](seckeychainfindinternetpassword(______________________________)~d28513.md) — Finds the first Internet password based on the attributes passed. *(deprecated)*
- [`SecKeychainAddGenericPassword(_:_:_:_:_:_:_:_:)`](seckeychainaddgenericpassword(________________)~cd08c6.md) — Adds a new generic password to a keychain. *(deprecated)*
- [`SecKeychainFindGenericPassword(_:_:_:_:_:_:_:_:)`](seckeychainfindgenericpassword(________________)~82b261.md) — Finds the first generic password based on the attributes passed. *(deprecated)*
- [`SecProtocolType`](secprotocoltype.md) — The protocol type associated with an Internet password.
- [`SecAuthenticationType`](secauthenticationtype.md) — The authentication type to use for an Internet password.
- [`SecPassword`](secpassword.md) — Contains information about a password.

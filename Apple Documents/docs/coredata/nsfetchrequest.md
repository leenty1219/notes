---
title: "NSFetchRequest"
path: /documentation/coredata/nsfetchrequest
url: https://developer.apple.com/documentation/coredata/nsfetchrequest
kind: class
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSFetchRequest

*Class*

A description of search criteria used to retrieve data from a persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSFetchRequest<ResultType> where ResultType : NSFetchRequestResult
```

## Overview

An instance of [`NSFetchRequest`](nsfetchrequest.md) collects the criteria needed to select and optionally to sort a group of [NSManagedObject](https://developer.apple.com/library/archive/releasenotes/Cocoa/CoreDataReleaseNotes/index.html#//apple_ref/doc/uid/TP40006503-SW6) managed objects held in an [`NSPersistentStore`](nspersistentstore.md) persistent store. A fetch request contains an [`NSEntityDescription`](nsentitydescription.md) or an entity name that specifies which entity to search. It frequently also contains:

- An [`NSPredicate`](../foundation/nspredicate.md) predicate that specifies which properties to filter by and the constraints on selection, such as, `“last name begins with a ‘J’”`. If you don’t specify a predicate, then the system fetches all instances of the entity that you specified, subject to other constraints. For more information, see [`fetch(_:)`](nsmanagedobjectcontext/fetch(__)-38ys1~8337b7.md).
- An array of [`NSSortDescriptor`](../foundation/nssortdescriptor.md) sort descriptors that specify how to order the returned objects, such as ascending by last name and then by first name.

You can also specify other aspects of a fetch request:

- **[`fetchLimit`](nsfetchrequest/fetchlimit.md)**: The maximum number of objects that a request returns
- **[`fetchOffset`](nsfetchrequest/fetchoffset.md)**: The number of objects to skip
- **[`affectedStores`](nsfetchrequest/affectedstores.md)**: Which data stores the request accesses
- **[`resultType`](nsfetchrequest/resulttype.md)**: Whether the fetch returns managed objects, object IDs, dictionaries, or a count
- **[`includesPropertyValues`](nsfetchrequest/includespropertyvalues.md) and**: Whether objects are fully populated with their properties
- **[`returnsObjectsAsFaults`](nsfetchrequest/returnsobjectsasfaults.md)**: Whether the objects are faults
- **[`includesSubentities`](nsfetchrequest/includessubentities.md)**: Whether the fetch includes subentities of the fetched entity
- **[`propertiesToFetch`](nsfetchrequest/propertiestofetch.md)**: Which properties to fetch
- **[`includesPendingChanges`](nsfetchrequest/includespendingchanges.md)**: Whether to include unsaved changes

Use [`execute()`](nsfetchrequest/execute().md) to perform the fetch directly on the managed object context that’s associated with the current queue. Or use one of the [`NSManagedObjectContext`](nsmanagedobjectcontext.md) methods such as [`perform(_:)`](nsmanagedobjectcontext/perform(__)~91d546.md) to execute the fetch.

> **Note**
>
>  When you execute an instance of [`NSFetchRequest`](nsfetchrequest.md), it always accesses the underlying persistent stores to retrieve the latest results.

In [`SwiftUI`](../swiftui.md), you can use a [`FetchRequest`](../swiftui/fetchrequest.md) property wrapper to execute the fetch and assign the results to a property. First, create the request:

```swift
let request: NSFetchRequest = {
    // Create a fetch request.
    let request = ShoppingItem.fetchRequest()
    
    // Limit the maximum number of items that the request returns.
    request.fetchLimit = 100
            
    // Filter the request results, such as to only return unchecked items.
    request.predicate = NSPredicate(format: "isChecked = false")
    
    // Sort the fetched results, such as ascending by name.
    request.sortDescriptors = [NSSortDescriptor(keyPath: \ShoppingItem.name, ascending: true)]

    return request
}()
```

Then use a [`FetchRequest`](../swiftui/fetchrequest.md) property wrapper with the request to declare a property that receives the objects that the fetch returns:

```swift
// Use a `FetchRequest` property wrapper to fetch the managed objects
// and assign the result.
@FetchRequest(fetchRequest: request) private var items: FetchedResults<ShoppingItem>
```

> **Tip**
>
>  If you don’t need to specify multiple properties of the fetch, you can avoid creating the fetch request separately and declare it in the property wrapper instead. See [`FetchRequest`](../swiftui/fetchrequest.md) for more information.

You often predefine fetch requests in an [`NSManagedObjectModel`](nsmanagedobjectmodel.md) managed object model to provide an API to retrieve a stored fetch request by name. Stored fetch requests can include placeholders for variable substitution, and serve as templates for later completion. Fetch request templates allow you to predefine queries with variables to substitute at runtime.

## Topics

### Managing the Fetch Request’s Entity

- [`init(entityName:)`](nsfetchrequest/init(entityname_)-5anoo~bbf24a.md) — Returns a fetch request configured with a given entity name.
- [`init()`](nsfetchrequest/init().md) — Creates a new fetch request.
- [`entityName`](nsfetchrequest/entityname.md) — The name of the entity the request is configured to fetch.
- [`entity`](nsfetchrequest/entity.md) — The entity specified for the fetch request.
- [`includesSubentities`](nsfetchrequest/includessubentities.md) — A Boolean value that indicates whether the fetch request includes subentities in the results.
- [`NSFetchRequestResultType`](nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.

### Specifying Fetch Constraints

- [`predicate`](nsfetchrequest/predicate.md) — The predicate of the fetch request.
- [`fetchLimit`](nsfetchrequest/fetchlimit.md) — The fetch limit of the fetch request.
- [`fetchOffset`](nsfetchrequest/fetchoffset.md) — The fetch offset of the fetch request.
- [`fetchBatchSize`](nsfetchrequest/fetchbatchsize.md) — The batch size of the objects specified in the fetch request.
- [`affectedStores`](nsfetchrequest/affectedstores.md) — An array of persistent stores specified for the fetch request.
- [`NSFetchRequestExpression`](nsfetchrequestexpression.md) — An expression that evaluates the result of a fetch request on a managed object context.
- [`NSExpressionDescription`](nsexpressiondescription.md) — An object that describes an expression to include with a fetch request.
- [`NSFetchedPropertyDescription`](nsfetchedpropertydescription.md) — A description object used to define which properties are fetched from Core Data.

### Sorting the Results

- [`sortDescriptors`](nsfetchrequest/sortdescriptors.md) — The sort descriptors of the fetch request.

### Prefetching Related Objects

- [`relationshipKeyPathsForPrefetching`](nsfetchrequest/relationshipkeypathsforprefetching.md) — The relationship key paths to prefetch along with the entity for the request.

### Managing How Results Are Returned

- [`resultType`](nsfetchrequest/resulttype.md) — The result type of the fetch request.
- [`includesPendingChanges`](nsfetchrequest/includespendingchanges.md) — A Boolean value that indicates whether, when the fetch is executed, it matches against currently unsaved changes in the managed object context.
- [`propertiesToFetch`](nsfetchrequest/propertiestofetch.md) — A collection of either property descriptions or string property names that specify which properties should be returned by the fetch.
- [`returnsDistinctResults`](nsfetchrequest/returnsdistinctresults.md) — A Boolean value that indicates whether the fetch request returns only distinct values for the fields specified by [`propertiesToFetch`](nsfetchrequest/propertiestofetch.md).
- [`includesPropertyValues`](nsfetchrequest/includespropertyvalues.md) — A Boolean value that indicates whether, when the fetch is executed, property data is obtained from the persistent store.
- [`shouldRefreshRefetchedObjects`](nsfetchrequest/shouldrefreshrefetchedobjects.md) — A Boolean value that indicates whether the property values of fetched objects will be updated with the current values in the persistent store.
- [`returnsObjectsAsFaults`](nsfetchrequest/returnsobjectsasfaults.md) — A Boolean value that indicates whether the objects resulting from a fetch request are faults.
- [`NSFetchRequestResultType`](nsfetchrequestresulttype.md) — Constants that specify the possible result types a fetch request can return.
- [`NSFetchRequestResult`](nsfetchrequestresult.md) — An abstract protocol used with parameterized fetch requests.

### Grouping and Filtering Dictionary Results

- [`propertiesToGroupBy`](nsfetchrequest/propertiestogroupby.md) — An array of objects that indicates how data should be grouped before a select statement is run in a SQL database.
- [`havingPredicate`](nsfetchrequest/havingpredicate.md) — The predicate used to filter rows being returned by a query containing a GROUP BY directive.

### Executing a Fetch Request Directly

- [`execute()`](nsfetchrequest/execute().md) — Executes the fetch request against the managed object context that is associated with the current queue.

### Initializers

- [`init(coder:)`](nsfetchrequest/init(coder_)~4dd5ba.md)
- [`init(entityName:)`](nsfetchrequest/init(entityname_)-yd3~36b93c.md)

## Relationships

### Inherits From

- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fetch requests

- [`NSAsynchronousFetchRequest`](nsasynchronousfetchrequest.md) — A fetch request that retrieves results asynchronously and supports progress notification.
- [`NSAsynchronousFetchResult`](nsasynchronousfetchresult.md) — A fetch result object that encompasses the response from an executed asynchronous fetch request.
- [`NSFetchedResultsController`](nsfetchedresultscontroller.md) — A controller that you use to manage the results of a Core Data fetch request and to display data to the user.

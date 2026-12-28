# Professions and career graph

[Design overview](../Overview.md) · [Items by profession](../ProfessionItems.md) · [Workplaces and floor plans](../Merebridge/README.md#workplaces) · [Progression rules](../Progression.md) · [Rationale for every node and connection](../CareerRationale.md)

Each profession page includes [everyday work](../WorldWork.md), two skill effects, a quest variation and a contribution another profession can use. The career graph is proposed for review. Everyone begins as a Student. Any one incoming arrow qualifies as the path prerequisite for the destination's placement. See [Progression](../Progression.md) for experience, branching, and switching rules.

```mermaid
flowchart LR
    Student --> Musician & Cook & Paramedic & Technician & Clerk & Courier
    Musician --> Actor & Journalist & EventPlanner
    Cook --> Actor & EventPlanner
    Paramedic --> Firefighter & Doctor
    Technician --> Electrician & Dispatcher & Designer
    Clerk --> Accountant & Journalist
    Courier --> SocialWorker & Dispatcher
    Actor --> Entertainer & Producer
    EventPlanner --> Entertainer & Entrepreneur
    Designer --> Inventor & Producer
    Journalist --> Producer & Politician
    Firefighter --> PoliceOfficer & Engineer
    Doctor --> Inventor & Politician
    Electrician --> Engineer & Inventor
    Dispatcher --> Engineer & PoliceOfficer
    Accountant --> Entrepreneur & Politician
    SocialWorker --> Politician & Entrepreneur
```

| Stage | Profession | Work and result | Everyday work |
| --- | --- | --- | --- |
| Foundation | [Student](Student.md) | Try community assignments and publish a Learning Portfolio. | [Restock a loan kit](Student.md#everyday-work) |
| First | [Musician](Musician.md) | Perform for an audience and publish an Audience Notice. | [Busk for passersby](Musician.md#everyday-work) |
| First | [Cook](Cook.md) | Prepare food for a service and publish a Meal Service Plan. | [Fill a counter order](Cook.md#everyday-work) |
| First | [Paramedic](Paramedic.md) | Coordinate a fictional response and publish a Response Handoff. | [Meet a stranded visitor](Paramedic.md#everyday-work) |
| First | [Technician](Technician.md) | Restore services and publish Service Status. | [Restore a faulty kiosk](Technician.md#everyday-work) |
| First | [Clerk](Clerk.md) | Organize requests and records and publish a Service Ticket. | [Route a walk-in](Clerk.md#everyday-work) |
| First | [Courier](Courier.md) | Plan routes and deliver goods and messages, producing a Delivery Record. | [Deliver a waiting parcel](Courier.md#everyday-work) |
| Second | [Actor](Actor.md) | Interpret a scene and deliver a Rehearsed Performance. | [Stand in for a missing partner](Actor.md#everyday-work) |
| Second | [Event Planner](EventPlanner.md) | Coordinate a public gathering and publish an Event Plan. | [Set up an empty pitch](EventPlanner.md#everyday-work) |
| Second | [Designer](Designer.md) | Design a solution around a user's needs and publish a Design Brief. | [Test a wayfinding sign](Designer.md#everyday-work) |
| Second | [Journalist](Journalist.md) | Verify claims and publish a Verified Bulletin. | [Correct a public notice](Journalist.md#everyday-work) |
| Second | [Firefighter](Firefighter.md) | Coordinate a site response and publish Site Readiness. | [Check a changed venue](Firefighter.md#everyday-work) |
| Second | [Doctor](Doctor.md) | Diagnose fictional cases and publish a Care Plan. | [Solve a fictional case](Doctor.md#everyday-work) |
| Second | [Electrician](Electrician.md) | Plan usable power and publish Power Availability. | [Balance a venue’s equipment](Electrician.md#everyday-work) |
| Second | [Dispatcher](Dispatcher.md) | Coordinate people, vehicles, and requests and publish a Dispatch Schedule. | [Connect a waiting load](Dispatcher.md#everyday-work) |
| Second | [Accountant](Accountant.md) | Reconcile finances and publish Budget Clearance. | [Clear an unmatched sale](Accountant.md#everyday-work) |
| Second | [Social Worker](SocialWorker.md) | Help residents navigate services and publish Referral Coverage. | [Connect a resident to a service](SocialWorker.md#everyday-work) |
| Third | [Entertainer](Entertainer.md) | Lead a live show and publish a Show Programme. | [Host an open stage](Entertainer.md#everyday-work) |
| Third | [Producer](Producer.md) | Assemble a creative project and publish a Production Plan. | [Cut a neighborhood reel](Producer.md#everyday-work) |
| Third | [Entrepreneur](Entrepreneur.md) | Shape a venture and publish a Business Plan. | [Trial a market stall](Entrepreneur.md#everyday-work) |
| Third | [Police Officer](PoliceOfficer.md) | Investigate reports and coordinate access through a Route Plan. | [Resolve a crossing conflict](PoliceOfficer.md#everyday-work) |
| Third | [Engineer](Engineer.md) | Design solutions for public spaces and systems and publish a Design Plan. | [Fix a bottleneck](Engineer.md#everyday-work) |
| Third | [Inventor](Inventor.md) | Combine tools and requirements into a Prototype Design. | [Build a working sample](Inventor.md#everyday-work) |
| Third | [Politician](Politician.md) | Negotiate public priorities and publish a Community Agreement. | [Broker a shared booking](Politician.md#everyday-work) |

The diagram omits spaces in multiword titles. Each profession page owns its work and outputs. The rationale document explains why the graph includes each profession and connection. Update it when revising the graph.

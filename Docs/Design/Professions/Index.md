# Professions and career graph

[Design overview](../Overview.md) · [Workplaces and floor plans](../Merebridge/README.md#workplaces) · [Progression rules](../Progression.md) · [Rationale for every node and connection](../CareerRationale.md)

This graph is proposed for review. Everyone begins as a Student. Any one incoming arrow qualifies as the path prerequisite for the destination's placement. See [Progression](../Progression.md) for experience, branching, and switching rules.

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

| Stage | Profession | Work and result |
| --- | --- | --- |
| Foundation | [Student](Student.md) | Try community assignments and publish a Learning Portfolio. |
| First | [Musician](Musician.md) | Perform for an audience and publish an Audience Notice. |
| First | [Cook](Cook.md) | Prepare food for a service and publish a Meal Service Plan. |
| First | [Paramedic](Paramedic.md) | Coordinate a fictional response and publish a Response Handoff. |
| First | [Technician](Technician.md) | Restore services and publish Service Status. |
| First | [Clerk](Clerk.md) | Organize requests and records and publish a Service Ticket. |
| First | [Courier](Courier.md) | Plan routes and deliver goods and messages, producing a Delivery Record. |
| Second | [Actor](Actor.md) | Interpret a scene and deliver a Rehearsed Performance. |
| Second | [Event Planner](EventPlanner.md) | Coordinate a public gathering and publish an Event Plan. |
| Second | [Designer](Designer.md) | Design a solution around a user's needs and publish a Design Brief. |
| Second | [Journalist](Journalist.md) | Verify claims and publish a Verified Bulletin. |
| Second | [Firefighter](Firefighter.md) | Coordinate a site response and publish Site Readiness. |
| Second | [Doctor](Doctor.md) | Diagnose fictional cases and publish a Care Plan. |
| Second | [Electrician](Electrician.md) | Plan usable power and publish Power Availability. |
| Second | [Dispatcher](Dispatcher.md) | Coordinate people, vehicles, and requests and publish a Dispatch Schedule. |
| Second | [Accountant](Accountant.md) | Reconcile finances and publish Budget Clearance. |
| Second | [Social Worker](SocialWorker.md) | Help residents navigate services and publish Referral Coverage. |
| Third | [Entertainer](Entertainer.md) | Lead a live show and publish a Show Programme. |
| Third | [Producer](Producer.md) | Assemble a creative project and publish a Production Plan. |
| Third | [Entrepreneur](Entrepreneur.md) | Shape a venture and publish a Business Plan. |
| Third | [Police Officer](PoliceOfficer.md) | Investigate reports and coordinate access through a Route Plan. |
| Third | [Engineer](Engineer.md) | Design solutions for public spaces and systems and publish a Design Plan. |
| Third | [Inventor](Inventor.md) | Combine tools and requirements into a Prototype Design. |
| Third | [Politician](Politician.md) | Negotiate public priorities and publish a Community Agreement. |

The diagram omits spaces in multiword titles. Each profession page owns its work and outputs. The rationale document explains why the graph includes each profession and connection. Update it when revising the graph.

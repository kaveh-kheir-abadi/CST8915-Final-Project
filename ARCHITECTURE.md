# Best Buy Cloud-Native Architecture

```mermaid
flowchart TD
    Customer[Customer]
    Employee[Employee]
    Manager[Manager]

    subgraph AKS["Azure Kubernetes Service"]
        SF["Store Front - Vue.js"]
        SA["Store Admin - Vue.js"]
        OS["Order Service - Node.js"]
        PS["Product Service - Rust"]
        MS["Makeline Service - Go"]
        CM["Kubernetes ConfigMap"]
        WI["Workload Identity"]
    end

    subgraph Azure["Azure Managed Services"]
        SB["Azure Service Bus - orders"]
        DB["Azure Cosmos DB for NoSQL"]
        EH["Azure Event Hubs - sales-events"]
        ASA["Azure Stream Analytics"]
        Blob["Azure Blob Storage"]
        MI["Managed Identity"]
    end

    subgraph CICD["CI/CD Pipeline"]
        GH["GitHub Repository"]
        GA["GitHub Actions - 5 Workflows"]
        DH["Docker Hub - 5 Images"]
        GH --> GA
        GA -->|Build and Push| DH
    end

    Customer -->|HTTP| SF
    Employee -->|HTTP| SA

    SF -->|Browse Products| PS
    SF -->|Submit Order| OS
    SA -->|Manage Products| PS
    SA -->|Fetch and Complete Orders| MS

    OS -->|Publish Order| SB
    SB -->|Receive Order| MS
    MS -->|Persist and Update Orders| DB
    MS -->|Publish Completed Sales| EH

    EH --> ASA
    ASA -->|Revenue per Product| Blob
    Blob -->|Analytics Results| Manager

    CM -.-> OS
    CM -.-> MS
    WI -.-> MI
    MI -.-> SB
    MI -.-> DB
    MI -.-> EH

    GA -->|Deploy| AKS
    DH -->|Pull Images| AKS

    classDef frontend fill:#0046BE,color:#fff,stroke:#003399
    classDef backend fill:#e3f2fd,color:#000,stroke:#1976d2
    classDef managed fill:#fff2cc,color:#000,stroke:#d6b656
    classDef pipeline fill:#e8f5e9,color:#000,stroke:#388e3c

    class SF,SA frontend
    class OS,PS,MS backend
    class SB,DB,EH,ASA,Blob,MI managed
    class GH,GA,DH pipeline
```


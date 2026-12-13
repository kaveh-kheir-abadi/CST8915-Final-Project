# Azure Monthly Cost Estimation

## Overview

This estimate represents the monthly operating cost of the Best Buy
cloud-native retail prototype for 10,000 orders per month.

- Region: Belgium Central
- Currency: CAD
- Pricing model: Pay-as-you-go
- Operating time: 730 hours per month
- Pricing date: December 12, 2026
- Student credits and taxes are excluded.

## Workload Assumptions

| Metric | Estimated Monthly Usage |
|---|---:|
| Customer orders | 10,000 |
| Average product lines per order | 3 |
| Sales events | 30,000 |
| Service Bus operations | 100,000 |
| Cosmos DB request units | 5 million |
| Cosmos DB storage | 1 GB |
| Blob storage | 1 GB |
| Blob write operations | 30,000 |
| Blob read operations | 10,000 |
| Load Balancer data processing | 20 GB |
| Internet outbound traffic | 10 GB |

## Monthly Azure Cost Breakdown

| Azure Service | Configuration and Pricing Basis | Monthly Cost (CAD) |
|---|---|---:|
| AKS Management | Free tier | 0.00 |
| Virtual Machine | Standard_D2as_v4 Linux, 730 hours x $0.1489 | 108.70 |
| Managed OS Disk | Premium SSD P10, 128 GB | 31.03 |
| Public IP Addresses | 3 Standard Static IPs x 730 hours x $0.0072 | 15.77 |
| Standard Load Balancer | First 5 rules and 20 GB processed | 26.28 |
| Azure Service Bus | Basic, 100,000 operations | 0.01 |
| Cosmos DB Requests | Serverless, 5 million RU x $0.4366 | 2.18 |
| Cosmos DB Storage | 1 GB x $0.3579 | 0.36 |
| Azure Event Hubs | Basic, 1 TU x 730 hours x $0.0215, plus events | 15.70 |
| Azure Stream Analytics | Standard V2, 1/3 SU x 730 hours x $0.5788 | 140.84 |
| Azure Blob Storage | Hot LRS, capacity and transactions | 0.27 |
| Internet Bandwidth | 10 GB within the assumed free allowance | 0.00 |
| Managed Identity | No additional charge | 0.00 |
| Defender for Containers | Free pricing tier | 0.00 |
| **Estimated Total** | | **341.13** |

Individual values are rounded independently.

## Cost per Order

Estimated monthly cost: CAD $341.13

Monthly orders: 10,000

Estimated infrastructure cost per order:

$341.13 / 10,000 = CAD $0.0341

## Cost Optimization

The prototype uses the following cost optimization strategies:

- AKS Free management tier.
- A single AKS worker node.
- Serverless Cosmos DB.
- Basic Service Bus and Event Hubs tiers.
- Minimum Standard V2 Stream Analytics capacity.
- Locally redundant Blob Storage.
- Managed Identity instead of an additional credential storage service.
- Docker Hub for container image storage.
- GitHub Actions for automated builds and deployments.

Stream Analytics and the AKS worker node are the largest cost
contributors. Stopping resources when they are not required can
reduce development and demonstration expenses.

## Pricing Sources

Prices were retrieved from the Microsoft Azure Retail Prices API
using CAD currency and the Belgium Central region. Global pricing
meters were used for Standard Load Balancer charges.

- Azure Pricing Calculator:
  https://azure.microsoft.com/en-ca/pricing/calculator/

- Azure Retail Prices API:
  https://prices.azure.com/api/retail/prices

- Azure Retail Prices API Documentation:
  https://learn.microsoft.com/en-us/rest/api/cost-management/retail-prices/azure-retail-prices

- Azure Kubernetes Service:
  https://azure.microsoft.com/en-ca/pricing/details/kubernetes-service/

- Azure Load Balancer:
  https://azure.microsoft.com/en-ca/pricing/details/load-balancer/

- Azure Stream Analytics:
  https://azure.microsoft.com/en-ca/pricing/details/stream-analytics/

- Azure Cosmos DB:
  https://azure.microsoft.com/en-ca/pricing/details/cosmos-db/

- Azure Service Bus:
  https://azure.microsoft.com/en-ca/pricing/details/service-bus/

- Azure Event Hubs:
  https://azure.microsoft.com/en-ca/pricing/details/event-hubs/

- Azure Blob Storage:
  https://azure.microsoft.com/en-ca/pricing/details/storage/blobs/

## Limitations

This is a planning estimate rather than an actual Azure invoice.
Workload consumption is assumed, not measured through a
10,000-order load test.

The single-node deployment is intended for a student prototype
and does not provide production-grade high availability.

Actual charges may vary based on request complexity, traffic,
storage growth, disk transactions, monitoring, pricing changes,
and additional services.

The estimate assumes continuous operation throughout the month,
without student credits, taxes, or promotional discounts.

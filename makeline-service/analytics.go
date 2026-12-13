package main

import (
	"context"
	"encoding/json"
	"log"
	"math"
	"os"
	"time"

	"github.com/Azure/azure-sdk-for-go/sdk/azidentity"
	"github.com/Azure/azure-sdk-for-go/sdk/messaging/azeventhubs/v2"
)

type SalesEvent struct {
	OrderID     string  `json:"orderId"`
	ProductID   int     `json:"productId"`
	Quantity    int     `json:"quantity"`
	UnitPrice   float64 `json:"unitPrice"`
	Revenue     float64 `json:"revenue"`
	CompletedAt string  `json:"completedAt"`
}

func publishSalesEvents(order Order) error {
	namespace := os.Getenv("AZURE_EVENTHUB_NAMESPACE")
	hubName := os.Getenv("AZURE_EVENTHUB_NAME")

	if namespace == "" || hubName == "" {
		log.Println("Sales analytics is disabled")
		return nil
	}

	ctx, cancel := context.WithTimeout(
		context.Background(), 15*time.Second,
	)
	defer cancel()

	credential, err := azidentity.NewDefaultAzureCredential(nil)
	if err != nil {
		return err
	}

	producer, err := azeventhubs.NewProducerClient(
		namespace, hubName, credential, nil,
	)
	if err != nil {
		return err
	}

	defer producer.Close(ctx)

	batch, err := producer.NewEventDataBatch(ctx, nil)
	if err != nil {
		return err
	}

	completedAt := time.Now().UTC().Format(time.RFC3339)

	for _, item := range order.Items {
		event := SalesEvent{
			OrderID:     order.OrderID,
			ProductID:   item.Product,
			Quantity:    item.Quantity,
			UnitPrice:   item.Price,
			Revenue:     math.Round(item.Price*float64(item.Quantity)*100) / 100,
			CompletedAt: completedAt,
		}

		body, err := json.Marshal(event)
		if err != nil {
			return err
		}

		err = batch.AddEventData(
			&azeventhubs.EventData{Body: body}, nil,
		)
		if err != nil {
			return err
		}
	}

	if len(order.Items) == 0 {
		return nil
	}

	if err := producer.SendEventDataBatch(ctx, batch, nil); err != nil {
		return err
	}

	log.Printf("Sales events published for order %s", order.OrderID)

	return nil
}

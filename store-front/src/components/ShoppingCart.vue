<template>
  <div class="shopping-cart" v-if="hasCartItems">
    <table class="shopping-cart-table">
      <thead>
        <tr>
          <th>Item</th>
          <th>Quantity</th>
          <th>Price</th>
          <th>Total</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="item in cartItems" :key="item.product.id">
          <td>{{ item.product.name }}</td>
          <td>{{ item.quantity }}</td>
          <td>${{ Number(item.product.price).toFixed(2) }}</td>
          <td>${{ getItemTotal(item) }}</td>
          <td><button @click="removeFromCart(item)">Remove</button></td>
        </tr>
      </tbody>
    </table>
    <div class="cart-summary">
      <p>Total Items: {{ totalItems }}</p>
      <h2>Grand Total: ${{ grandTotal }} CAD</h2>
    </div>
    <button class="checkout-button" @click="submitOrder">Checkout</button>
  </div>
  <div class="shopping-cart" v-else>
    <h3>Your shopping cart is empty</h3>
  </div>
</template>

<script>
export default {
  name: 'ShoppingCart',
  props: ['cartItems'],
  computed: {
    hasCartItems() {
      return this.cartItems.length > 0
    },
    totalItems() {
      return this.cartItems.reduce(
        (total, item) => total + Number(item.quantity), 0
      )
    },
    grandTotal() {
      return this.cartItems.reduce(
        (total, item) => total + item.quantity * item.product.price, 0
      ).toFixed(2)
    }
  },
  methods: {
    getItemTotal(item) {
      const quantity = item.quantity
      const price = item.product.price
      const total = quantity * price
      return total.toFixed(2)
    },
    removeFromCart(item) {
      const index = this.cartItems.indexOf(item)
      if (index > -1) {
        this.$emit('removeFromCart', index)
      }
    },
    submitOrder() {
      this.$emit('submitOrder')
    }
  }
}
</script>
<style scoped>
.cart-summary {
  align-self: flex-end;
  text-align: right;
  padding: 20px;
  margin: 20px;
  background-color: #F2F5FA;
  border-radius: 8px;
  border: 1px solid #ddd;
}

.cart-summary h2 {
  color: #0046BE;
  margin: 10px 0;
}
</style>
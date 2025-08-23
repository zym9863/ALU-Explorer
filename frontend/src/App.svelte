<script lang="ts">
  import router from 'svelte-spa-router'
  import { routes } from './routes'
  import Navigation from './components/common/Navigation.svelte'
</script>

<div class="app">
  <Navigation />
  <main class="main-content">
    <svelte:component this={router} {routes} />
  </main>
</div>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen',
      'Ubuntu', 'Cantarell', 'Open Sans', 'Helvetica Neue', sans-serif;
    background-color: #f5f5f5;
  }

  .app {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }

  .main-content {
    flex: 1;
    padding: 2rem;
    max-width: 1200px;
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
  }

  :global(*) {
    box-sizing: border-box;
  }

  :global(.card) {
    background: white;
    border-radius: 8px;
    padding: 1.5rem;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
    margin-bottom: 1rem;
  }

  :global(.btn) {
    background: #007bff;
    color: white;
    border: none;
    padding: 0.5rem 1rem;
    border-radius: 4px;
    cursor: pointer;
    font-size: 0.9rem;
    transition: background-color 0.2s;
  }

  :global(.btn:hover) {
    background: #0056b3;
  }

  :global(.btn:disabled) {
    background: #6c757d;
    cursor: not-allowed;
  }

  :global(.input) {
    border: 1px solid #ddd;
    padding: 0.5rem;
    border-radius: 4px;
    font-size: 0.9rem;
    width: 100%;
  }

  :global(.input:focus) {
    outline: none;
    border-color: #007bff;
    box-shadow: 0 0 0 2px rgba(0, 123, 255, 0.25);
  }

  :global(.select) {
    border: 1px solid #ddd;
    padding: 0.5rem;
    border-radius: 4px;
    font-size: 0.9rem;
    background: white;
    cursor: pointer;
  }
</style>

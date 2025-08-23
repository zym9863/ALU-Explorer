<script lang="ts">
  import { link, location } from 'svelte-spa-router'
  import { Calculator, Cpu, Home } from 'lucide-svelte'

  /**
   * 导航菜单项配置
   */
  const navItems = [
    { path: '/', label: '首页', icon: Home },
    { path: '/arithmetic', label: '算术运算', icon: Calculator },
    { path: '/circuit', label: '电路模拟', icon: Cpu },
  ]
</script>

<nav class="navbar">
  <div class="nav-container">
    <div class="nav-brand">
      <h1>ALU Explorer</h1>
      <span class="subtitle">算术逻辑单元浏览器</span>
    </div>
    
    <ul class="nav-menu">
      {#each navItems as item}
        <li class="nav-item">
          <a 
            href={item.path} 
            use:link 
            class="nav-link"
            class:active={$location === item.path}
          >
            <svelte:component this={item.icon} size={18} />
            <span>{item.label}</span>
          </a>
        </li>
      {/each}
    </ul>
  </div>
</nav>

<style>
  .navbar {
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    color: white;
    padding: 1rem 0;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  .nav-container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 0 2rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .nav-brand h1 {
    margin: 0;
    font-size: 1.5rem;
    font-weight: 600;
  }

  .subtitle {
    font-size: 0.8rem;
    opacity: 0.9;
    display: block;
    margin-top: 0.2rem;
  }

  .nav-menu {
    display: flex;
    list-style: none;
    margin: 0;
    padding: 0;
    gap: 1rem;
  }

  .nav-item {
    margin: 0;
  }

  .nav-link {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    color: white;
    text-decoration: none;
    border-radius: 6px;
    transition: all 0.2s ease;
    font-weight: 500;
  }

  .nav-link:hover {
    background: rgba(255, 255, 255, 0.1);
    transform: translateY(-1px);
  }

  .nav-link.active {
    background: rgba(255, 255, 255, 0.2);
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  @media (max-width: 768px) {
    .nav-container {
      flex-direction: column;
      gap: 1rem;
    }

    .nav-menu {
      flex-wrap: wrap;
      justify-content: center;
    }

    .subtitle {
      text-align: center;
    }
  }
</style>

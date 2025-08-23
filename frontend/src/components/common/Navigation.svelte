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
    background: var(--gradient-background);
    color: white;
    padding: var(--spacing-md) 0;
    box-shadow: var(--shadow-lg);
    position: relative;
    backdrop-filter: blur(10px);
  }

  /* 玻璃态背景效果 */
  .navbar::before {
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: var(--gradient-glass);
    pointer-events: none;
  }

  .nav-container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 0 var(--spacing-xl);
    display: flex;
    justify-content: space-between;
    align-items: center;
    position: relative;
    z-index: 1;
  }

  .nav-brand h1 {
    margin: 0;
    font-size: 1.75rem;
    font-weight: 700;
    letter-spacing: -0.025em;
    background: linear-gradient(135deg, #ffffff 0%, #f8f9ff 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    text-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  .subtitle {
    font-size: 0.75rem;
    opacity: 0.85;
    display: block;
    margin-top: var(--spacing-xs);
    font-weight: 400;
    letter-spacing: 0.025em;
  }

  .nav-menu {
    display: flex;
    list-style: none;
    margin: 0;
    padding: 0;
    gap: var(--spacing-xs);
  }

  .nav-item {
    margin: 0;
  }

  .nav-link {
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
    padding: var(--spacing-sm) var(--spacing-md);
    color: white;
    text-decoration: none;
    border-radius: var(--radius-lg);
    transition: all var(--transition-medium);
    font-weight: 500;
    font-size: 0.875rem;
    position: relative;
    overflow: hidden;
    backdrop-filter: blur(5px);
  }

  /* 悬停时的波纹效果 */
  .nav-link::before {
    content: '';
    position: absolute;
    top: 50%;
    left: 50%;
    width: 0;
    height: 0;
    background: radial-gradient(circle, rgba(255, 255, 255, 0.3) 0%, transparent 70%);
    border-radius: 50%;
    transform: translate(-50%, -50%);
    transition: width var(--transition-medium), height var(--transition-medium);
    pointer-events: none;
  }

  .nav-link:hover::before {
    width: 120%;
    height: 120%;
  }

  .nav-link:hover {
    background: rgba(255, 255, 255, 0.15);
    transform: translateY(-2px);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
  }

  .nav-link.active {
    background: rgba(255, 255, 255, 0.25);
    box-shadow: var(--shadow-md);
    backdrop-filter: blur(10px);
  }

  .nav-link.active::after {
    content: '';
    position: absolute;
    bottom: 0;
    left: var(--spacing-sm);
    right: var(--spacing-sm);
    height: 2px;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.8), transparent);
    border-radius: 1px;
  }

  /* 图标动画效果 */
  .nav-link :global(svg) {
    transition: all var(--transition-fast);
  }

  .nav-link:hover :global(svg) {
    transform: scale(1.1);
  }

  /* 响应式设计改进 */
  @media (max-width: 768px) {
    .nav-container {
      flex-direction: column;
      gap: var(--spacing-lg);
      padding: 0 var(--spacing-md);
    }

    .nav-brand {
      text-align: center;
    }

    .nav-brand h1 {
      font-size: 1.5rem;
    }

    .subtitle {
      font-size: 0.7rem;
    }

    .nav-menu {
      flex-wrap: wrap;
      justify-content: center;
      gap: var(--spacing-sm);
    }

    .nav-link {
      padding: var(--spacing-sm);
      font-size: 0.8rem;
    }
  }

  /* 微动画增强 */
  @keyframes navItemPulse {
    0%, 100% { 
      transform: scale(1); 
      opacity: 1; 
    }
    50% { 
      transform: scale(1.05); 
      opacity: 0.9; 
    }
  }

  .nav-link.active {
    animation: navItemPulse 2s ease-in-out infinite;
  }
</style>

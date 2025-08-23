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
  /* 现代化设计系统变量 */
  :global(:root) {
    /* 主色调 */
    --primary-50: #f0f4ff;
    --primary-100: #e0e7ff;
    --primary-200: #c7d2fe;
    --primary-300: #a5b4fc;
    --primary-400: #818cf8;
    --primary-500: #6366f1;
    --primary-600: #4f46e5;
    --primary-700: #4338ca;
    --primary-800: #3730a3;
    --primary-900: #312e81;
    
    /* 中性色 */
    --neutral-50: #fafafa;
    --neutral-100: #f4f4f5;
    --neutral-200: #e4e4e7;
    --neutral-300: #d4d4d8;
    --neutral-400: #a1a1aa;
    --neutral-500: #71717a;
    --neutral-600: #52525b;
    --neutral-700: #3f3f46;
    --neutral-800: #27272a;
    --neutral-900: #18181b;
    
    /* 语义色彩 */
    --success-500: #22c55e;
    --success-100: #dcfce7;
    --warning-500: #f59e0b;
    --warning-100: #fef3c7;
    --error-500: #ef4444;
    --error-100: #fee2e2;
    
    /* 渐变色 */
    --gradient-primary: linear-gradient(135deg, var(--primary-600) 0%, var(--primary-700) 100%);
    --gradient-background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    --gradient-hero: linear-gradient(135deg, var(--primary-50) 0%, var(--primary-100) 100%);
    --gradient-glass: linear-gradient(135deg, rgba(255, 255, 255, 0.1) 0%, rgba(255, 255, 255, 0.05) 100%);
    
    /* 阴影系统 */
    --shadow-sm: 0 1px 2px 0 rgba(0, 0, 0, 0.05);
    --shadow-md: 0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06);
    --shadow-lg: 0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -2px rgba(0, 0, 0, 0.05);
    --shadow-xl: 0 20px 25px -5px rgba(0, 0, 0, 0.1), 0 10px 10px -5px rgba(0, 0, 0, 0.04);
    --shadow-2xl: 0 25px 50px -12px rgba(0, 0, 0, 0.25);
    
    /* 边框半径 */
    --radius-sm: 0.375rem;
    --radius-md: 0.5rem;
    --radius-lg: 0.75rem;
    --radius-xl: 1rem;
    --radius-2xl: 1.5rem;
    
    /* 间距系统 */
    --spacing-xs: 0.25rem;
    --spacing-sm: 0.5rem;
    --spacing-md: 1rem;
    --spacing-lg: 1.5rem;
    --spacing-xl: 2rem;
    --spacing-2xl: 3rem;
    
    /* 字体 */
    --font-sans: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Roboto', 'Oxygen', 'Ubuntu', 'Cantarell', 'Open Sans', 'Helvetica Neue', sans-serif;
    --font-mono: ui-monospace, SFMono-Regular, 'SF Mono', Monaco, Inconsolata, 'Roboto Mono', 'Courier New', monospace;
    
    /* 过渡动画 */
    --transition-fast: 0.15s ease;
    --transition-medium: 0.3s ease;
    --transition-slow: 0.5s ease;
  }

  :global(body) {
    margin: 0;
    padding: 0;
    font-family: var(--font-sans);
    background: var(--gradient-hero);
    color: var(--neutral-800);
    line-height: 1.6;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
  }

  .app {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    position: relative;
  }

  .main-content {
    flex: 1;
    padding: var(--spacing-xl);
    max-width: 1200px;
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
    position: relative;
    z-index: 1;
  }

  :global(*) {
    box-sizing: border-box;
  }

  /* 现代化卡片组件 */
  :global(.card) {
    background: white;
    border-radius: var(--radius-xl);
    padding: var(--spacing-xl);
    box-shadow: var(--shadow-md);
    margin-bottom: var(--spacing-md);
    border: 1px solid var(--neutral-200);
    transition: all var(--transition-medium);
    position: relative;
    overflow: hidden;
  }

  :global(.card::before) {
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 1px;
    background: var(--gradient-primary);
    opacity: 0;
    transition: opacity var(--transition-medium);
  }

  :global(.card:hover) {
    transform: translateY(-2px);
    box-shadow: var(--shadow-lg);
  }

  :global(.card:hover::before) {
    opacity: 1;
  }

  /* 现代化按钮系统 */
  :global(.btn) {
    background: var(--primary-600);
    color: white;
    border: none;
    padding: var(--spacing-sm) var(--spacing-md);
    border-radius: var(--radius-md);
    cursor: pointer;
    font-size: 0.875rem;
    font-weight: 500;
    transition: all var(--transition-fast);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--spacing-xs);
    position: relative;
    overflow: hidden;
  }

  :global(.btn::before) {
    content: '';
    position: absolute;
    top: 0;
    left: -100%;
    width: 100%;
    height: 100%;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.2), transparent);
    transition: left var(--transition-medium);
  }

  :global(.btn:hover::before) {
    left: 100%;
  }

  :global(.btn:hover) {
    background: var(--primary-700);
    transform: translateY(-1px);
    box-shadow: var(--shadow-md);
  }

  :global(.btn:active) {
    transform: translateY(0);
  }

  :global(.btn:disabled) {
    background: var(--neutral-400);
    cursor: not-allowed;
    transform: none;
    box-shadow: none;
  }

  :global(.btn:disabled::before) {
    display: none;
  }

  /* 现代化输入框 */
  :global(.input) {
    border: 2px solid var(--neutral-200);
    padding: var(--spacing-sm) 0.75rem;
    border-radius: var(--radius-md);
    font-size: 0.875rem;
    width: 100%;
    background: white;
    transition: all var(--transition-fast);
    font-family: var(--font-sans);
  }

  :global(.input:focus) {
    outline: none;
    border-color: var(--primary-500);
    box-shadow: 0 0 0 3px var(--primary-100);
    transform: translateY(-1px);
  }

  :global(.input:hover:not(:focus)) {
    border-color: var(--neutral-300);
  }

  :global(.input.invalid) {
    border-color: var(--error-500);
    box-shadow: 0 0 0 3px var(--error-100);
  }

  /* 现代化选择器 */
  :global(.select) {
    border: 2px solid var(--neutral-200);
    padding: var(--spacing-sm) 0.75rem;
    border-radius: var(--radius-md);
    font-size: 0.875rem;
    background: white;
    cursor: pointer;
    transition: all var(--transition-fast);
    font-family: var(--font-sans);
  }

  :global(.select:focus) {
    outline: none;
    border-color: var(--primary-500);
    box-shadow: 0 0 0 3px var(--primary-100);
  }

  :global(.select:hover) {
    border-color: var(--neutral-300);
  }

  /* 滚动条样式 */
  :global(::-webkit-scrollbar) {
    width: 8px;
    height: 8px;
  }

  :global(::-webkit-scrollbar-track) {
    background: var(--neutral-100);
    border-radius: var(--radius-sm);
  }

  :global(::-webkit-scrollbar-thumb) {
    background: var(--neutral-300);
    border-radius: var(--radius-sm);
  }

  :global(::-webkit-scrollbar-thumb:hover) {
    background: var(--neutral-400);
  }

  /* 响应式设计 */
  @media (max-width: 768px) {
    .main-content {
      padding: var(--spacing-md);
    }

    :global(.card) {
      padding: var(--spacing-lg);
    }
  }
</style>

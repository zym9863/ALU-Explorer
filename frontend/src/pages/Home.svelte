<script lang="ts">
  import { link } from 'svelte-spa-router'
  import { Calculator, Cpu, ArrowRight } from 'lucide-svelte'
</script>

<div class="home">
  <!-- 动态背景粒子效果 -->
  <div class="background-particles">
    {#each Array(20) as _, i}
      <div class="particle" style="--delay: {i * 0.2}s; --x: {Math.random() * 100}%; --y: {Math.random() * 100}%;"></div>
    {/each}
  </div>

  <div class="hero">
    <div class="hero-content">
      <h1 class="hero-title">ALU Explorer</h1>
      <p class="hero-subtitle">
        探索算术逻辑单元的奥秘，通过可视化学习计算机底层运算原理
      </p>
      <div class="hero-stats">
        <div class="stat-item">
          <span class="stat-number">2</span>
          <span class="stat-label">核心模块</span>
        </div>
        <div class="stat-item">
          <span class="stat-number">∞</span>
          <span class="stat-label">运算可能</span>
        </div>
        <div class="stat-item">
          <span class="stat-number">100%</span>
          <span class="stat-label">可视化</span>
        </div>
      </div>
    </div>
  </div>

  <div class="features">
    <div class="feature-card" style="--animation-delay: 0.1s">
      <div class="feature-icon">
        <Calculator size={48} />
      </div>
      <h2>整数运算可视化</h2>
      <p>
        支持二进制、十进制、十六进制的整数运算，
        以动画形式展示加法、减法、乘法、除法的详细计算过程。
      </p>
      <a href="/arithmetic" use:link class="feature-link">
        开始计算 <ArrowRight size={16} />
      </a>
    </div>

    <div class="feature-card" style="--animation-delay: 0.3s">
      <div class="feature-icon">
        <Cpu size={48} />
      </div>
      <h2>电路交互式模拟</h2>
      <p>
        提供可视化的电路模拟环境，观察数据信号在逻辑门之间的传递过程，
        理解组合逻辑电路的工作原理。
      </p>
      <a href="/circuit" use:link class="feature-link">
        模拟电路 <ArrowRight size={16} />
      </a>
    </div>
  </div>

  <div class="info-section">
    <h2 class="section-title">学习目标</h2>
    <div class="info-grid">
      <div class="info-item" style="--animation-delay: 0.1s">
        <div class="info-icon">💻</div>
        <h3>理解数字表示</h3>
        <p>掌握二进制、十进制、十六进制之间的转换关系</p>
      </div>
      <div class="info-item" style="--animation-delay: 0.2s">
        <div class="info-icon">⚡</div>
        <h3>算术运算原理</h3>
        <p>深入了解计算机如何执行基本的算术运算</p>
      </div>
      <div class="info-item" style="--animation-delay: 0.3s">
        <div class="info-icon">🔧</div>
        <h3>逻辑电路设计</h3>
        <p>学习组合逻辑电路的构建和信号传播过程</p>
      </div>
      <div class="info-item" style="--animation-delay: 0.4s">
        <div class="info-icon">🏗️</div>
        <h3>硬件实现</h3>
        <p>理解软件运算在硬件层面的实现方式</p>
      </div>
    </div>
  </div>
</div>

<style>
  .home {
    max-width: 1000px;
    margin: 0 auto;
    position: relative;
  }

  /* 动态背景粒子效果 */
  .background-particles {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    z-index: 0;
  }

  .particle {
    position: absolute;
    width: 4px;
    height: 4px;
    background: var(--primary-400);
    border-radius: 50%;
    opacity: 0.3;
    left: var(--x);
    top: var(--y);
    animation: float 6s ease-in-out infinite var(--delay);
  }

  @keyframes float {
    0%, 100% { 
      transform: translateY(0px) scale(1); 
      opacity: 0.3; 
    }
    50% { 
      transform: translateY(-20px) scale(1.2); 
      opacity: 0.8; 
    }
  }

  /* Hero区域优化 */
  .hero {
    text-align: center;
    padding: var(--spacing-2xl) 0;
    background: linear-gradient(135deg, 
      rgba(99, 102, 241, 0.05) 0%, 
      rgba(139, 92, 246, 0.05) 50%, 
      rgba(79, 70, 229, 0.05) 100%);
    border-radius: var(--radius-2xl);
    margin-bottom: var(--spacing-2xl);
    position: relative;
    overflow: hidden;
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.1);
  }

  .hero::before {
    content: '';
    position: absolute;
    top: -50%;
    left: -50%;
    width: 200%;
    height: 200%;
    background: radial-gradient(circle, rgba(99, 102, 241, 0.1) 0%, transparent 70%);
    animation: rotate 20s linear infinite;
    pointer-events: none;
  }

  @keyframes rotate {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .hero-content {
    position: relative;
    z-index: 1;
  }

  .hero-title {
    font-size: clamp(2.5rem, 5vw, 4rem);
    margin: 0 0 var(--spacing-lg) 0;
    background: var(--gradient-primary);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    font-weight: 800;
    letter-spacing: -0.02em;
    text-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
  }

  .hero-subtitle {
    font-size: clamp(1rem, 2.5vw, 1.25rem);
    color: var(--neutral-600);
    margin: 0 auto var(--spacing-xl) auto;
    max-width: 600px;
    line-height: 1.6;
    font-weight: 400;
  }

  .hero-stats {
    display: flex;
    justify-content: center;
    gap: var(--spacing-xl);
    margin-top: var(--spacing-xl);
  }

  .stat-item {
    text-align: center;
    padding: var(--spacing-lg);
    background: rgba(255, 255, 255, 0.8);
    border-radius: var(--radius-lg);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.2);
    box-shadow: var(--shadow-sm);
    transition: all var(--transition-medium);
  }

  .stat-item:hover {
    transform: translateY(-4px);
    box-shadow: var(--shadow-lg);
  }

  .stat-number {
    display: block;
    font-size: 2rem;
    font-weight: 700;
    color: var(--primary-600);
    margin-bottom: var(--spacing-xs);
  }

  .stat-label {
    display: block;
    font-size: 0.875rem;
    color: var(--neutral-600);
    font-weight: 500;
  }

  /* 功能卡片优化 */
  .features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
    gap: var(--spacing-xl);
    margin-bottom: var(--spacing-2xl);
  }

  .feature-card {
    background: rgba(255, 255, 255, 0.95);
    padding: var(--spacing-xl);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-md);
    text-align: center;
    transition: all var(--transition-medium);
    position: relative;
    overflow: hidden;
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.2);
    animation: slideInUp 0.8s ease-out var(--animation-delay, 0s) both;
  }

  @keyframes slideInUp {
    from {
      opacity: 0;
      transform: translateY(30px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .feature-card::before {
    content: '';
    position: absolute;
    top: 0;
    left: -100%;
    width: 100%;
    height: 100%;
    background: linear-gradient(90deg, transparent, rgba(99, 102, 241, 0.1), transparent);
    transition: left var(--transition-slow);
  }

  .feature-card:hover::before {
    left: 100%;
  }

  .feature-card:hover {
    transform: translateY(-6px) scale(1.02);
    box-shadow: var(--shadow-xl);
  }

  .feature-icon {
    color: var(--primary-600);
    margin-bottom: var(--spacing-lg);
    display: flex;
    justify-content: center;
  }

  .feature-icon :global(svg) {
    transition: all var(--transition-medium);
  }

  .feature-card:hover .feature-icon :global(svg) {
    transform: scale(1.1) rotate(5deg);
  }

  .feature-card h2 {
    margin: 0 0 var(--spacing-lg) 0;
    color: var(--neutral-800);
    font-size: 1.5rem;
    font-weight: 600;
  }

  .feature-card p {
    color: var(--neutral-600);
    line-height: 1.6;
    margin-bottom: var(--spacing-lg);
    font-size: 1rem;
  }

  .feature-link {
    display: inline-flex;
    align-items: center;
    gap: var(--spacing-sm);
    color: var(--primary-600);
    text-decoration: none;
    font-weight: 600;
    padding: var(--spacing-sm) var(--spacing-lg);
    border: 2px solid var(--primary-600);
    border-radius: var(--radius-lg);
    transition: all var(--transition-medium);
    position: relative;
    overflow: hidden;
  }

  .feature-link::before {
    content: '';
    position: absolute;
    top: 0;
    left: -100%;
    width: 100%;
    height: 100%;
    background: var(--primary-600);
    transition: left var(--transition-medium);
    z-index: -1;
  }

  .feature-link:hover::before {
    left: 0;
  }

  .feature-link:hover {
    color: white;
    transform: translateY(-2px);
    box-shadow: var(--shadow-md);
  }

  /* 学习目标区域优化 */
  .info-section {
    background: rgba(255, 255, 255, 0.95);
    padding: var(--spacing-xl);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-lg);
    backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.2);
  }

  .section-title {
    text-align: center;
    margin: 0 0 var(--spacing-xl) 0;
    color: var(--neutral-800);
    font-size: 2rem;
    font-weight: 700;
    background: var(--gradient-primary);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .info-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: var(--spacing-lg);
  }

  .info-item {
    text-align: center;
    padding: var(--spacing-lg);
    transition: all var(--transition-medium);
    border-radius: var(--radius-lg);
    animation: slideInUp 0.8s ease-out var(--animation-delay, 0s) both;
  }

  .info-item:hover {
    background: rgba(99, 102, 241, 0.05);
    transform: translateY(-4px);
  }

  .info-icon {
    font-size: 2.5rem;
    margin-bottom: var(--spacing-md);
    display: block;
  }

  .info-item h3 {
    margin: 0 0 var(--spacing-sm) 0;
    color: var(--primary-700);
    font-size: 1.125rem;
    font-weight: 600;
  }

  .info-item p {
    margin: 0;
    color: var(--neutral-600);
    font-size: 0.875rem;
    line-height: 1.5;
  }

  /* 响应式设计 */
  @media (max-width: 768px) {
    .hero-title {
      font-size: 2.5rem;
    }

    .hero-subtitle {
      font-size: 1rem;
    }

    .hero-stats {
      flex-direction: column;
      gap: var(--spacing-md);
      align-items: center;
    }

    .stat-item {
      padding: var(--spacing-md);
      width: 120px;
    }

    .features {
      grid-template-columns: 1fr;
      gap: var(--spacing-lg);
    }

    .feature-card {
      padding: var(--spacing-lg);
    }

    .info-grid {
      grid-template-columns: 1fr;
      gap: var(--spacing-md);
    }

    .info-section {
      padding: var(--spacing-lg);
    }

    .particle {
      display: none; /* 在移动设备上隐藏粒子以提升性能 */
    }
  }
</style>

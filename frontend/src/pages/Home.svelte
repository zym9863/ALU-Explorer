<script lang="ts">
  import { link } from 'svelte-spa-router'
  import { Calculator, Cpu, ArrowRight } from 'lucide-svelte'
</script>

<div class="home">
  <div class="hero">
    <h1>ALU Explorer</h1>
    <p class="hero-subtitle">
      探索算术逻辑单元的奥秘，通过可视化学习计算机底层运算原理
    </p>
  </div>

  <div class="features">
    <div class="feature-card">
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

    <div class="feature-card">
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
    <h2>学习目标</h2>
    <div class="info-grid">
      <div class="info-item">
        <h3>理解数字表示</h3>
        <p>掌握二进制、十进制、十六进制之间的转换关系</p>
      </div>
      <div class="info-item">
        <h3>算术运算原理</h3>
        <p>深入了解计算机如何执行基本的算术运算</p>
      </div>
      <div class="info-item">
        <h3>逻辑电路设计</h3>
        <p>学习组合逻辑电路的构建和信号传播过程</p>
      </div>
      <div class="info-item">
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
  }

  .hero {
    text-align: center;
    padding: 3rem 0;
    background: linear-gradient(135deg, #f5f7fa 0%, #c3cfe2 100%);
    border-radius: 12px;
    margin-bottom: 3rem;
  }

  .hero h1 {
    font-size: 3rem;
    margin: 0 0 1rem 0;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .hero-subtitle {
    font-size: 1.2rem;
    color: #666;
    margin: 0;
    max-width: 600px;
    margin: 0 auto;
    line-height: 1.6;
  }

  .features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
    gap: 2rem;
    margin-bottom: 3rem;
  }

  .feature-card {
    background: white;
    padding: 2rem;
    border-radius: 12px;
    box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
    text-align: center;
    transition: transform 0.2s ease, box-shadow 0.2s ease;
  }

  .feature-card:hover {
    transform: translateY(-4px);
    box-shadow: 0 8px 25px rgba(0, 0, 0, 0.15);
  }

  .feature-icon {
    color: #667eea;
    margin-bottom: 1rem;
  }

  .feature-card h2 {
    margin: 0 0 1rem 0;
    color: #333;
  }

  .feature-card p {
    color: #666;
    line-height: 1.6;
    margin-bottom: 1.5rem;
  }

  .feature-link {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    color: #667eea;
    text-decoration: none;
    font-weight: 600;
    padding: 0.5rem 1rem;
    border: 2px solid #667eea;
    border-radius: 6px;
    transition: all 0.2s ease;
  }

  .feature-link:hover {
    background: #667eea;
    color: white;
  }

  .info-section {
    background: white;
    padding: 2rem;
    border-radius: 12px;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  .info-section h2 {
    text-align: center;
    margin: 0 0 2rem 0;
    color: #333;
  }

  .info-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 1.5rem;
  }

  .info-item {
    text-align: center;
    padding: 1rem;
  }

  .info-item h3 {
    margin: 0 0 0.5rem 0;
    color: #667eea;
  }

  .info-item p {
    margin: 0;
    color: #666;
    font-size: 0.9rem;
    line-height: 1.5;
  }

  @media (max-width: 768px) {
    .hero h1 {
      font-size: 2rem;
    }

    .hero-subtitle {
      font-size: 1rem;
    }

    .features {
      grid-template-columns: 1fr;
    }

    .feature-card {
      padding: 1.5rem;
    }
  }
</style>

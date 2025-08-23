<script lang="ts">
  import { onMount } from 'svelte'
  import ArithmeticForm from '../components/arithmetic/ArithmeticForm.svelte'
  import CalculationSteps from '../components/arithmetic/CalculationSteps.svelte'
  import NumberConverter from '../components/arithmetic/NumberConverter.svelte'
  import type { ArithmeticRequest, ArithmeticResponse } from '../types/arithmetic'

  let calculationResult: ArithmeticResponse | null = null
  let isCalculating = false
  let error: string | null = null

  /**
   * 处理算术运算请求
   */
  async function handleCalculation(request: ArithmeticRequest) {
    isCalculating = true
    error = null
    calculationResult = null

    try {
      const response = await fetch('/api/arithmetic/calculate', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify(request),
      })

      if (!response.ok) {
        throw new Error(`计算失败: ${response.statusText}`)
      }

      calculationResult = await response.json()
    } catch (err) {
      error = err instanceof Error ? err.message : '计算过程中发生未知错误'
      console.error('计算错误:', err)
    } finally {
      isCalculating = false
    }
  }

  /**
   * 清除计算结果
   */
  function clearResults() {
    calculationResult = null
    error = null
  }
</script>

<div class="arithmetic-calculator">
  <div class="page-header">
    <h1>整数运算可视化</h1>
    <p>输入两个整数，选择运算类型，观看详细的计算过程</p>
  </div>

  <div class="calculator-layout">
    <!-- 输入表单 -->
    <div class="input-section">
      <div class="card">
        <h2>运算设置</h2>
        <ArithmeticForm 
          on:calculate={e => handleCalculation(e.detail)}
          on:clear={clearResults}
          disabled={isCalculating}
        />
        
        {#if error}
          <div class="error-message">
            <strong>错误:</strong> {error}
          </div>
        {/if}
      </div>

      <!-- 数字转换器 -->
      <div class="card">
        <h2>进制转换器</h2>
        <NumberConverter />
      </div>
    </div>

    <!-- 计算结果 -->
    <div class="result-section">
      {#if isCalculating}
        <div class="card">
          <div class="loading">
            <div class="spinner"></div>
            <p>正在计算中...</p>
          </div>
        </div>
      {:else if calculationResult}
        <div class="card">
          <h2>计算结果</h2>
          <div class="result-summary">
            <div class="result-value">
              <strong>结果:</strong> {calculationResult.result}
            </div>
            <div class="result-representations">
              <div class="representation">
                <span class="label">二进制:</span>
                <span class="value">{calculationResult.result_representations.binary}</span>
              </div>
              <div class="representation">
                <span class="label">十进制:</span>
                <span class="value">{calculationResult.result_representations.decimal}</span>
              </div>
              <div class="representation">
                <span class="label">十六进制:</span>
                <span class="value">{calculationResult.result_representations.hexadecimal}</span>
              </div>
            </div>
          </div>
        </div>

        <div class="card">
          <h2>计算步骤</h2>
          <CalculationSteps steps={calculationResult.steps} />
        </div>
      {:else}
        <div class="card placeholder">
          <div class="placeholder-content">
            <h3>等待计算</h3>
            <p>请在左侧输入运算参数并点击计算按钮</p>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .arithmetic-calculator {
    max-width: 1200px;
    margin: 0 auto;
    position: relative;
  }

  .page-header {
    text-align: center;
    margin-bottom: var(--spacing-xl);
    padding: var(--spacing-xl);
    background: rgba(255, 255, 255, 0.8);
    backdrop-filter: blur(10px);
    border-radius: var(--radius-xl);
    border: 1px solid rgba(255, 255, 255, 0.2);
    box-shadow: var(--shadow-md);
  }

  .page-header h1 {
    margin: 0 0 var(--spacing-sm) 0;
    color: var(--neutral-800);
    font-size: 2.25rem;
    font-weight: 700;
    background: var(--gradient-primary);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .page-header p {
    margin: 0;
    color: var(--neutral-600);
    font-size: 1.125rem;
    font-weight: 400;
  }

  .calculator-layout {
    display: grid;
    grid-template-columns: 420px 1fr;
    gap: var(--spacing-xl);
    align-items: start;
  }

  .input-section {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-lg);
    position: sticky;
    top: var(--spacing-xl);
  }

  .result-section {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-lg);
  }

  .card h2 {
    margin: 0 0 var(--spacing-lg) 0;
    color: var(--neutral-800);
    font-size: 1.375rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
  }

  .card h2::before {
    content: '';
    width: 4px;
    height: 1.5rem;
    background: var(--gradient-primary);
    border-radius: var(--radius-sm);
  }

  /* 错误消息样式优化 */
  .error-message {
    background: var(--error-100);
    color: var(--error-500);
    padding: var(--spacing-md);
    border-radius: var(--radius-md);
    border-left: 4px solid var(--error-500);
    margin-top: var(--spacing-lg);
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
    animation: slideInDown 0.3s ease-out;
  }

  .error-message::before {
    content: '⚠️';
    font-size: 1.25rem;
  }

  @keyframes slideInDown {
    from {
      opacity: 0;
      transform: translateY(-10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  /* 加载状态样式优化 */
  .loading {
    text-align: center;
    padding: var(--spacing-2xl);
    color: var(--neutral-600);
  }

  .spinner {
    width: 48px;
    height: 48px;
    border: 4px solid var(--neutral-200);
    border-top: 4px solid var(--primary-600);
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin: 0 auto var(--spacing-lg) auto;
  }

  .spinner::after {
    content: '';
    position: absolute;
    top: 50%;
    left: 50%;
    width: 24px;
    height: 24px;
    border: 2px solid var(--primary-300);
    border-top: 2px solid transparent;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    animation: spin 0.5s linear infinite reverse;
  }

  @keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .loading p {
    font-size: 1.125rem;
    font-weight: 500;
    margin: 0;
  }

  /* 计算结果样式优化 */
  .result-summary {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-lg);
  }

  .result-value {
    font-size: 1.375rem;
    font-weight: 600;
    padding: var(--spacing-lg);
    background: linear-gradient(135deg, var(--primary-50) 0%, var(--primary-100) 100%);
    border-radius: var(--radius-lg);
    border-left: 4px solid var(--primary-600);
    display: flex;
    align-items: center;
    gap: var(--spacing-sm);
    animation: fadeInUp 0.5s ease-out;
  }

  .result-value::before {
    content: '🎯';
    font-size: 1.5rem;
  }

  @keyframes fadeInUp {
    from {
      opacity: 0;
      transform: translateY(20px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .result-representations {
    display: grid;
    gap: var(--spacing-sm);
    animation: fadeInUp 0.6s ease-out 0.1s both;
  }

  .representation {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--spacing-md);
    background: rgba(255, 255, 255, 0.8);
    border-radius: var(--radius-md);
    border: 1px solid var(--neutral-200);
    transition: all var(--transition-medium);
    position: relative;
    overflow: hidden;
  }

  .representation::before {
    content: '';
    position: absolute;
    left: -100%;
    top: 0;
    bottom: 0;
    width: 100%;
    background: linear-gradient(90deg, transparent, rgba(99, 102, 241, 0.05), transparent);
    transition: left var(--transition-medium);
  }

  .representation:hover::before {
    left: 100%;
  }

  .representation:hover {
    transform: translateX(4px);
    box-shadow: var(--shadow-sm);
    border-color: var(--primary-200);
  }

  .representation .label {
    font-weight: 600;
    color: var(--neutral-700);
    display: flex;
    align-items: center;
    gap: var(--spacing-xs);
  }

  .representation .label::before {
    content: '';
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--primary-400);
  }

  .representation .value {
    font-family: var(--font-mono);
    color: var(--neutral-800);
    font-weight: 500;
    background: var(--neutral-100);
    padding: var(--spacing-xs) var(--spacing-sm);
    border-radius: var(--radius-sm);
    font-size: 0.875rem;
  }

  /* 占位符样式优化 */
  .placeholder {
    text-align: center;
    padding: var(--spacing-2xl);
    color: var(--neutral-500);
    background: linear-gradient(135deg, var(--neutral-50) 0%, var(--neutral-100) 100%);
    position: relative;
    overflow: hidden;
  }

  .placeholder::before {
    content: '';
    position: absolute;
    top: -50%;
    left: -50%;
    width: 200%;
    height: 200%;
    background: radial-gradient(circle, rgba(99, 102, 241, 0.03) 0%, transparent 70%);
    animation: rotate 20s linear infinite;
    pointer-events: none;
  }

  .placeholder-content {
    position: relative;
    z-index: 1;
  }

  .placeholder-content h3 {
    margin: 0 0 var(--spacing-sm) 0;
    color: var(--neutral-600);
    font-size: 1.25rem;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--spacing-sm);
  }

  .placeholder-content h3::before {
    content: '⏳';
    font-size: 1.5rem;
  }

  .placeholder-content p {
    margin: 0;
    font-size: 1rem;
    line-height: 1.5;
  }

  /* 响应式设计优化 */
  @media (max-width: 1024px) {
    .calculator-layout {
      grid-template-columns: 1fr;
      gap: var(--spacing-lg);
    }

    .input-section {
      position: static;
    }
  }

  @media (max-width: 768px) {
    .page-header {
      padding: var(--spacing-lg);
    }

    .page-header h1 {
      font-size: 1.875rem;
    }

    .page-header p {
      font-size: 1rem;
    }

    .calculator-layout {
      gap: var(--spacing-md);
    }

    .result-value {
      font-size: 1.125rem;
      padding: var(--spacing-md);
    }

    .representation {
      padding: var(--spacing-sm);
    }

    .placeholder {
      padding: var(--spacing-xl);
    }
  }
</style>

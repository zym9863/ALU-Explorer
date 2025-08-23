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
  }

  .page-header {
    text-align: center;
    margin-bottom: 2rem;
  }

  .page-header h1 {
    margin: 0 0 0.5rem 0;
    color: #333;
  }

  .page-header p {
    margin: 0;
    color: #666;
    font-size: 1.1rem;
  }

  .calculator-layout {
    display: grid;
    grid-template-columns: 400px 1fr;
    gap: 2rem;
    align-items: start;
  }

  .input-section {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .result-section {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .card h2 {
    margin: 0 0 1rem 0;
    color: #333;
    font-size: 1.2rem;
  }

  .error-message {
    background: #fee;
    color: #c33;
    padding: 0.75rem;
    border-radius: 4px;
    border: 1px solid #fcc;
    margin-top: 1rem;
  }

  .loading {
    text-align: center;
    padding: 2rem;
  }

  .spinner {
    width: 40px;
    height: 40px;
    border: 4px solid #f3f3f3;
    border-top: 4px solid #667eea;
    border-radius: 50%;
    animation: spin 1s linear infinite;
    margin: 0 auto 1rem auto;
  }

  @keyframes spin {
    0% { transform: rotate(0deg); }
    100% { transform: rotate(360deg); }
  }

  .result-summary {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .result-value {
    font-size: 1.2rem;
    padding: 1rem;
    background: #f8f9fa;
    border-radius: 6px;
    border-left: 4px solid #667eea;
  }

  .result-representations {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .representation {
    display: flex;
    justify-content: space-between;
    padding: 0.5rem;
    background: #f8f9fa;
    border-radius: 4px;
  }

  .representation .label {
    font-weight: 600;
    color: #666;
  }

  .representation .value {
    font-family: 'Courier New', monospace;
    color: #333;
  }

  .placeholder {
    text-align: center;
    padding: 3rem 2rem;
    color: #999;
  }

  .placeholder-content h3 {
    margin: 0 0 0.5rem 0;
  }

  .placeholder-content p {
    margin: 0;
  }

  @media (max-width: 768px) {
    .calculator-layout {
      grid-template-columns: 1fr;
    }
  }
</style>

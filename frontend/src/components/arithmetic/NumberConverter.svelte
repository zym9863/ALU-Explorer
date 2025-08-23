<script lang="ts">
  import { Copy, Check } from 'lucide-svelte'
  import type { NumberBase } from '../../types/arithmetic'

  let inputValue = '42'
  let inputBase: NumberBase = 'Decimal'
  let copiedField: string | null = null

  // 转换结果
  let binaryResult = ''
  let decimalResult = ''
  let hexResult = ''
  let error = ''

  /**
   * 解析不同进制的数字
   */
  function parseNumber(value: string, base: NumberBase): number | null {
    if (!value.trim()) return null
    
    const cleaned = value.trim().toLowerCase()
    
    try {
      switch (base) {
        case 'Binary':
          const binaryStr = cleaned.replace(/^0b/, '')
          if (!/^[01]+$/.test(binaryStr)) throw new Error('无效的二进制数字')
          return parseInt(binaryStr, 2)
        
        case 'Decimal':
          if (!/^-?\d+$/.test(cleaned)) throw new Error('无效的十进制数字')
          return parseInt(cleaned, 10)
        
        case 'Hexadecimal':
          const hexStr = cleaned.replace(/^0x/, '')
          if (!/^[0-9a-f]+$/.test(hexStr)) throw new Error('无效的十六进制数字')
          return parseInt(hexStr, 16)
        
        default:
          throw new Error('不支持的进制')
      }
    } catch (err) {
      throw err
    }
  }

  /**
   * 格式化数字为指定进制
   */
  function formatNumber(num: number, base: NumberBase): string {
    switch (base) {
      case 'Binary':
        return num >= 0 ? `0b${num.toString(2)}` : `-0b${(-num).toString(2)}`
      case 'Decimal':
        return num.toString(10)
      case 'Hexadecimal':
        return num >= 0 ? `0x${num.toString(16).toUpperCase()}` : `-0x${(-num).toString(16).toUpperCase()}`
      default:
        return ''
    }
  }

  /**
   * 执行转换
   */
  function convert() {
    error = ''
    binaryResult = ''
    decimalResult = ''
    hexResult = ''

    try {
      const number = parseNumber(inputValue, inputBase)
      if (number === null) {
        error = '请输入有效的数字'
        return
      }

      // 检查数字范围（避免过大的数字）
      if (Math.abs(number) > Number.MAX_SAFE_INTEGER) {
        error = '数字过大，请输入较小的数字'
        return
      }

      binaryResult = formatNumber(number, 'Binary')
      decimalResult = formatNumber(number, 'Decimal')
      hexResult = formatNumber(number, 'Hexadecimal')
    } catch (err) {
      error = err instanceof Error ? err.message : '转换失败'
    }
  }

  /**
   * 复制到剪贴板
   */
  async function copyToClipboard(text: string, field: string) {
    try {
      await navigator.clipboard.writeText(text)
      copiedField = field
      setTimeout(() => {
        copiedField = null
      }, 2000)
    } catch (err) {
      console.error('复制失败:', err)
    }
  }

  /**
   * 使用转换结果作为输入
   */
  function useAsInput(value: string, base: NumberBase) {
    inputValue = value.replace(/^0[bx]/, '')
    inputBase = base
    convert()
  }

  // 响应式转换
  $: if (inputValue || inputBase) {
    convert()
  }
</script>

<div class="number-converter">
  <!-- 输入区域 -->
  <div class="input-section">
    <div class="form-group">
      <label for="converter-input">输入数字:</label>
      <div class="input-with-select">
        <input
          id="converter-input"
          type="text"
          bind:value={inputValue}
          placeholder="输入要转换的数字"
          class="input"
          class:error={error}
        />
        <select bind:value={inputBase} class="select">
          <option value="Binary">二进制</option>
          <option value="Decimal">十进制</option>
          <option value="Hexadecimal">十六进制</option>
        </select>
      </div>
    </div>

    {#if error}
      <div class="error-message">
        {error}
      </div>
    {/if}
  </div>

  <!-- 转换结果 -->
  {#if !error && (binaryResult || decimalResult || hexResult)}
    <div class="results-section">
      <h4>转换结果:</h4>
      
      <div class="result-item">
        <div class="result-label">二进制:</div>
        <div class="result-value">
          <code>{binaryResult}</code>
          <div class="result-actions">
            <button
              class="action-btn"
              on:click={() => copyToClipboard(binaryResult, 'binary')}
              title="复制"
            >
              {#if copiedField === 'binary'}
                <Check size={14} />
              {:else}
                <Copy size={14} />
              {/if}
            </button>
            <button
              class="action-btn"
              on:click={() => useAsInput(binaryResult, 'Binary')}
              title="作为输入使用"
            >
              使用
            </button>
          </div>
        </div>
      </div>

      <div class="result-item">
        <div class="result-label">十进制:</div>
        <div class="result-value">
          <code>{decimalResult}</code>
          <div class="result-actions">
            <button
              class="action-btn"
              on:click={() => copyToClipboard(decimalResult, 'decimal')}
              title="复制"
            >
              {#if copiedField === 'decimal'}
                <Check size={14} />
              {:else}
                <Copy size={14} />
              {/if}
            </button>
            <button
              class="action-btn"
              on:click={() => useAsInput(decimalResult, 'Decimal')}
              title="作为输入使用"
            >
              使用
            </button>
          </div>
        </div>
      </div>

      <div class="result-item">
        <div class="result-label">十六进制:</div>
        <div class="result-value">
          <code>{hexResult}</code>
          <div class="result-actions">
            <button
              class="action-btn"
              on:click={() => copyToClipboard(hexResult, 'hexadecimal')}
              title="复制"
            >
              {#if copiedField === 'hexadecimal'}
                <Check size={14} />
              {:else}
                <Copy size={14} />
              {/if}
            </button>
            <button
              class="action-btn"
              on:click={() => useAsInput(hexResult, 'Hexadecimal')}
              title="作为输入使用"
            >
              使用
            </button>
          </div>
        </div>
      </div>
    </div>
  {/if}

  <!-- 使用说明 -->
  <div class="help-section">
    <h4>格式说明:</h4>
    <ul>
      <li><strong>二进制:</strong> 只能包含 0 和 1，可选前缀 0b</li>
      <li><strong>十进制:</strong> 普通数字，支持负数</li>
      <li><strong>十六进制:</strong> 0-9 和 A-F，可选前缀 0x</li>
    </ul>
  </div>
</div>

<style>
  .number-converter {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .form-group label {
    font-weight: 600;
    color: #333;
    font-size: 0.9rem;
  }

  .input-with-select {
    display: flex;
    gap: 0.5rem;
  }

  .input-with-select .input {
    flex: 1;
  }

  .input-with-select .select {
    min-width: 100px;
  }

  .input.error {
    border-color: #dc3545;
    box-shadow: 0 0 0 2px rgba(220, 53, 69, 0.25);
  }

  .error-message {
    color: #dc3545;
    font-size: 0.8rem;
    padding: 0.5rem;
    background: #fee;
    border: 1px solid #fcc;
    border-radius: 4px;
  }

  .results-section h4,
  .help-section h4 {
    margin: 0 0 0.75rem 0;
    color: #333;
    font-size: 1rem;
  }

  .result-item {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem;
    background: #f8f9fa;
    border-radius: 4px;
    margin-bottom: 0.5rem;
  }

  .result-label {
    font-weight: 600;
    color: #666;
    min-width: 80px;
  }

  .result-value {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .result-value code {
    background: white;
    padding: 0.25rem 0.5rem;
    border-radius: 3px;
    border: 1px solid #ddd;
    font-family: 'Courier New', monospace;
    flex: 1;
  }

  .result-actions {
    display: flex;
    gap: 0.25rem;
  }

  .action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0.25rem 0.5rem;
    background: white;
    border: 1px solid #ddd;
    border-radius: 3px;
    cursor: pointer;
    font-size: 0.8rem;
    transition: all 0.2s ease;
  }

  .action-btn:hover {
    background: #f0f0f0;
    border-color: #bbb;
  }

  .help-section {
    background: #f8f9fa;
    padding: 1rem;
    border-radius: 6px;
    border: 1px solid #e9ecef;
  }

  .help-section ul {
    margin: 0;
    padding-left: 1.5rem;
  }

  .help-section li {
    margin-bottom: 0.25rem;
    font-size: 0.9rem;
    color: #666;
  }

  .help-section strong {
    color: #333;
  }
</style>
